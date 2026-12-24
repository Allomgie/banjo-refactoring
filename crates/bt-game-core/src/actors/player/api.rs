//! The index-based interface through which actors query and change the player;
//! in Rust, methods on the player.
//!
//! Nothing is ported here yet. The TUs this module receives are listed under
//! `bt_game::actors::player::api` in `docs/TU_MAP.md` and `docs/TU_MAP_OVERLAYS.md`.

pub mod actions;
pub mod main_player;
pub mod queries;
pub mod services;
pub mod state;

use crate::actors::framework::markers::MarkerId;
use crate::actors::player::AbilityId;
use crate::actors::player::AnchorId;
use crate::actors::player::AttackKind;
use crate::actors::player::ControlLock;
use crate::actors::player::InterruptId;
use crate::actors::player::InterruptReply;
use crate::actors::player::MediumClass;
use crate::actors::player::MovementClass;
use crate::actors::player::PlayerSlot;
use crate::actors::player::PlayerStateTimerId;
use crate::actors::player::TransformationId;
use crate::actors::player::TransformationMask;
use crate::actors::player::appearance::animation::AnimControllerRef;
use crate::actors::player::state_machine::HitSource;
use crate::actors::player::state_machine::WalkPace;
use crate::actors::player::state_machine::drone::ArrivalHook;
use crate::subsystems::camera::CameraRef;
use bt_core::math::vec3::ShortVec3;
use bt_core::math::vec3::Vec3;

/// F4. `player::api`: what the rest of the game asks of a player by its slot,
/// or of the main player. A wrapper that only looks the player up is one
/// item with its callee (R-facade); the method stands for both.
pub trait PlayerWorld {
    /// `func_800F6438`. Whether the slot holds a player in play (the word as it is, 0 for an empty slot).
    fn is_present(&mut self, player: PlayerSlot) -> bool;
    /// `func_80090128`. `is_present` of the main player, as the word.
    fn main_player_present(&mut self) -> i32;
    /// `func_800F6478`, `func_800F424C`. Whether the actors may notice the player: in play, not in a state with the traits 4 or 0x2000, not locked, its marker collidable, its input not frozen (and, for a player that is not controlled, the main player not a locked clockwork Kazooie).
    fn is_noticeable(&mut self, player: PlayerSlot) -> bool;
    /// `func_80090150`. `is_noticeable` of the main player, as the word.
    fn main_player_noticeable(&mut self) -> i32;
    /// `func_800F5A00`, `func_800F3BB0`. Where the player is.
    fn player_position_of(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_8008FE68`. Where the main player is.
    fn player_position(&mut self) -> Vec3;
    /// `func_800F5410`. The player's transformation.
    fn transformation_of(&mut self, player: PlayerSlot) -> TransformationId;
    /// `func_8008FD48`. The main player's transformation.
    fn main_player_transformation(&mut self) -> TransformationId;
    /// `func_800F64A4`. Whether the player's transformation is in the mask.
    fn has_transformation_in(
        &mut self,
        player: PlayerSlot,
        transformations: TransformationMask,
    ) -> bool;
    /// `func_8008FF6C`, `func_800F5C94`. The main player's movement class.
    fn main_player_movement_class(&mut self) -> MovementClass;
    /// `func_800F5F24`, `func_800F5F50`. The player's yaw; the yaw it turns to.
    fn yaw_of(&mut self, player: PlayerSlot) -> f32;
    fn ideal_yaw_of(&mut self, player: PlayerSlot) -> f32;
    /// `func_800F5AE0`. The player's pitch.
    fn pitch_of(&mut self, player: PlayerSlot) -> f32;
    /// `func_800F5A2C`, `func_800F3BD0`. One of the player's anchors.
    fn anchor_position(&mut self, player: PlayerSlot, anchor: AnchorId) -> Vec3;
    /// `func_8008FE94`. An anchor of the main player (4a group 1's `player_point`).
    fn main_player_anchor(&mut self, anchor: AnchorId) -> Vec3;
    /// `func_800F57C0`. The number of hit spheres of a player, 3. \[D\]
    fn hit_sphere_count(&mut self, player: PlayerSlot) -> i32;
    /// `func_800F5794`, `func_800F3B3C`. Where a hit sphere is, and its radius.
    fn hit_sphere(&mut self, player: PlayerSlot, index: i32) -> (Vec3, f32);
    /// `func_800F57F0`, `func_800F3B90`. `hit_sphere` of the first sphere.
    fn first_hit_sphere(&mut self, player: PlayerSlot) -> (Vec3, f32);
    /// `func_8008FE3C`. The main player's first hit sphere.
    fn main_player_hit_sphere(&mut self) -> (Vec3, f32);
    /// `func_800F5BC4`. The player's aim offset and its reach.
    fn aim_offset(&mut self, player: PlayerSlot) -> (Vec3, f32);
    /// `func_800F5BF0`. Stores the player's position plus the aim offset in `point`, whatever it held; returns the reach.
    fn add_aim_offset(&mut self, player: PlayerSlot, point: &mut Vec3) -> f32;
    /// `func_800F5B64`. The player's position raised by the collision's first size, and the second size. Group 4 names the pair. \[D\]
    fn collision_point(&mut self, player: PlayerSlot) -> (Vec3, f32);
    /// `func_800F6774`. Whether nothing keeps the player from interacting: no lock, no frozen input, not walking to a target as a drone, no state with the trait 4, the party not swapping, no map change under way.
    fn can_interact(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F4B8C`, `func_800F3930`. Whether the player can be talked to: `can_interact`, the transformation allowed, stable (or in one of the movement classes), not attacking, not in a special sequence.
    fn can_talk(
        &mut self,
        player: PlayerSlot,
        transformations: TransformationMask,
        classes: u32,
    ) -> bool;
    /// `func_800F4BB8`, `func_800F3A78`. As `can_talk`, for a talk started with the button: also the stick at rest and the button taken.
    fn can_talk_on_button(
        &mut self,
        player: PlayerSlot,
        transformations: TransformationMask,
        classes: u32,
    ) -> bool;
    /// `func_800F5FA8`, `func_800F5FE0`. Lock the talk button for a frame; free it. Both answer 1.
    fn take_talk_button(&mut self, player: PlayerSlot) -> bool;
    fn cancel_talk(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F52B8`, `func_8008EF3C`. The player's attack on a target; `NONE` (0) without one.
    fn attack_on(&mut self, player: PlayerSlot, target: Option<MarkerId>) -> AttackKind;
    /// `func_800F55D0`. The marker the player stands on.
    fn standing_on(&mut self, player: PlayerSlot) -> Option<MarkerId>;
    /// `func_800F5680`. The normal of the floor under the player.
    fn floor_normal_of(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_800F5470`. The lower end of the player's climb target.
    fn climb_bottom_of(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_800F5CC0`, `func_800F5CEC`. The player's stick: its angle, how far it is pushed.
    fn stick_angle_of(&mut self, player: PlayerSlot) -> f32;
    fn stick_distance_of(&mut self, player: PlayerSlot) -> f32;
    /// `func_800F6C5C`. Whether the player is stable.
    fn is_stable(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F6D24`. Whether a control lock is on the player.
    fn is_locked(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F5B0C`. The kind of the player's top control lock.
    fn control_lock_of(&mut self, player: PlayerSlot) -> ControlLock;
    /// `func_800F82D4`, `func_800F457C`. Pops the player's control lock (0) or pushes one.
    fn set_control_lock(&mut self, player: PlayerSlot, lock: ControlLock);
    /// `func_80090708`. `set_control_lock` of the main player.
    fn set_main_player_control_lock(&mut self, lock: ControlLock);
    /// `func_800F8300`, `func_800F45B0`. Pushes a control lock with a target.
    fn set_control_lock_at(&mut self, player: PlayerSlot, lock: ControlLock, target: Option<&Vec3>);
    /// `func_800F8004`. Whether the player's input is frozen: all buttons locked (or the buttons' byte +0x09) and the stick frozen (or its byte +0x65).
    fn input_frozen(&mut self, player: PlayerSlot) -> bool;
    /// `func_80090658`, `func_800F7F98`. Freezes or frees the main player's buttons and stick \[O1: the argument is only tested\].
    fn set_input_frozen(&mut self, frozen: bool);
    /// `func_800F8294`, `func_800F452C`. Puts the player at a point: the position, the collision, the water state, the camera's blocks and the common state follow.
    fn place(&mut self, player: PlayerSlot, position: &Vec3);
    /// `func_800F832C`, `func_800F45E0`. Sets the player's pitch, yaw and roll at once.
    fn set_rotation(&mut self, player: PlayerSlot, rotation: &Vec3);
    /// `func_800F8418`, `func_800F4648`. Makes the player's next move lead to the point.
    fn move_to(&mut self, player: PlayerSlot, position: &Vec3);
    /// `func_800F4924`, `func_800A17A8`. Changes the player's health by a (negative: damage) amount.
    fn change_health(&mut self, player: PlayerSlot, delta: i32);
    /// `func_800F4EC8`. Pushes the player out of a cylinder (the centre, the top and bottom above it, the radius), at a speed scaled by the player's size. The push itself (`func_8009F860`) is 4b-2's item, which this method calls (P2-39); whether it pushed.
    fn push_out_of_cylinder(
        &mut self,
        player: PlayerSlot,
        centre: &Vec3,
        top: f32,
        bottom: f32,
        radius: f32,
    ) -> bool;
    /// `func_800F4F34`. Pushes the player out of a sphere (the centre raised by `height`, the radius). The push itself (`func_8009FA20`) is 4b-2's item, which this method calls; 4c-2's `sphere_extent` (P) names the radius (P2-39); whether it pushed.
    fn push_out_of_sphere(
        &mut self,
        player: PlayerSlot,
        centre: &Vec3,
        height: f32,
        radius: f32,
    ) -> bool;
    /// `func_8008FB58`. `push_out_of_sphere` of the main player; whether it pushed.
    fn push_main_player_out_of_sphere(&mut self, centre: &Vec3, height: f32, radius: f32) -> bool;
    /// `func_800F5EF8`. The player's camera.
    fn camera_of(&mut self, player: PlayerSlot) -> Option<CameraRef>;
    /// `func_8008FFE8`. The main player's camera.
    fn main_player_camera(&mut self) -> Option<CameraRef>;
    /// `func_800F6640`. Whether the player's model is shown and the control mask lets it be drawn.
    fn is_drawn(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F6690`. The model's byte +0x18 (`PlayerModel::shown_in_own_view`, P2-72), as it is.
    fn model_shown_in_own_view(&mut self, player: PlayerSlot) -> i32;
    /// `func_800F51F0`. `func_80093504` of the player's model (4c-5's name, P2-72).
    fn model_to_world(&mut self, player: PlayerSlot, vector: &Vec3) -> Vec3;
    /// `func_800F4B4C`. Whether the player's state lacks the trait 0x200000.
    fn state_lacks_trait_200000(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F711C`. Whether the player's state is not a drone state (lacks the trait 8).
    fn is_not_drone(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F68B8`. Whether the player is a drone that walks to a target (mode 1).
    fn is_walking_as_drone(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F682C`. Whether the player can take an interrupt from the world now: not locked, noticeable, not invulnerable, in a state with an interrupt hook.
    fn can_be_interrupted(&mut self, player: PlayerSlot) -> bool;
    /// `func_80090038`. Sends the interrupt 0x58 with a position (whole units, converted) to the player whose marker it is.
    fn interrupt_58_at(&mut self, position: &ShortVec3, marker: MarkerId);
    /// `func_8008FE14`, `func_800F5704`. The actor id of what the main player carries; 0 for nothing.
    fn held_item(&mut self) -> i32;
    /// `func_8008FDEC`, `func_800F56D8`. The marker of what the main player carries.
    fn held_item_marker(&mut self) -> Option<MarkerId>;
    /// `func_80090818`, `func_800F87A4`. If the main player carries something in a state with the trait 0x400: sends the interrupt 0x16; whether it was accepted.
    fn held_item_ready(&mut self) -> bool;
    /// `func_800902E4`, `func_800F7200`. Whether the main player, within `radius` of the point (a negative radius: anywhere), hands the item to the receiver (`func_8008F568`).
    fn offers_item(&mut self, position: &Vec3, radius: f32, item: i32, receiver: MarkerId) -> bool;
    /// `func_80090768`, `func_800F83B8`. `func_800A3514` of the main player with a point; group 2 names it.
    fn hand_over_to(&mut self, position: &Vec3);
    fn advance_by_velocity(&mut self, player: PlayerSlot, velocity: &Vec3);
    fn state_lacks_trait_20000(&mut self, player: PlayerSlot) -> bool;
    fn can_use_current(&mut self, player: PlayerSlot) -> bool;
    fn push_out_of_box(&mut self, player: PlayerSlot, min: &Vec3, max: &Vec3) -> bool;
    fn push_out_of_centred_box(
        &mut self,
        player: PlayerSlot,
        centre: &Vec3,
        half_x: f32,
        half_y: f32,
        half_z: f32,
    ) -> bool;
    fn push_out_of_turned_box(
        &mut self,
        player: PlayerSlot,
        position: &Vec3,
        rotation: &Vec3,
        min: &Vec3,
        max: &Vec3,
    ) -> bool;
    fn first_person_view(&mut self, player: PlayerSlot) -> i32;
    fn transformation_mask_of(&mut self, player: PlayerSlot) -> TransformationMask;
    fn state_timer_of(&mut self, player: PlayerSlot, timer: PlayerStateTimerId) -> f32;
    fn held_kind(&mut self, player: PlayerSlot) -> u32;
    fn floor_contact(&mut self, player: PlayerSlot) -> i32;
    /// O6 exception (D9): a conversion that can stop lies between the three stores.
    fn whole_position_of(&mut self, player: PlayerSlot, out: &mut [i32; 3]);
    fn extent_bounds_of(&mut self, player: PlayerSlot) -> (f32, f32, f32);
    fn snowball_size_of(&mut self, player: PlayerSlot) -> f32;
    fn ideal_rotation_of(&mut self, player: PlayerSlot) -> Vec3;
    fn surface_height_of(&mut self, player: PlayerSlot) -> f32;
    fn lock_jump_button(&mut self, player: PlayerSlot);
    fn in_state_traits_400000(&mut self, player: PlayerSlot) -> bool;
    fn stands_still(&mut self, player: PlayerSlot) -> bool;
    fn in_class_a(&mut self, player: PlayerSlot) -> bool;
    fn is_coughing(&mut self, player: PlayerSlot) -> bool;
    fn in_state_6f(&mut self, player: PlayerSlot) -> bool;
    fn in_first_person_family(&mut self, player: PlayerSlot) -> bool;
    fn in_state_traits_200(&mut self, player: PlayerSlot) -> bool;
    fn has_flag_17(&mut self, player: PlayerSlot) -> bool;
    fn high_above_water(&mut self, player: PlayerSlot) -> bool;
    fn stable_on_water_floor(&mut self, player: PlayerSlot) -> bool;
    fn swimming_at_surface(&mut self, player: PlayerSlot) -> bool;
    fn in_climb_state(&mut self, player: PlayerSlot) -> bool;
    fn looks_in_first_person(&mut self, player: PlayerSlot) -> bool;
    fn strong_snowball(&mut self, player: PlayerSlot) -> bool;
    fn has_hook(&mut self, player: PlayerSlot) -> bool;
    fn in_class_2(&mut self, player: PlayerSlot) -> bool;
    fn is_busy(&mut self, player: PlayerSlot) -> bool;
    fn locked_and_shrugging(&mut self, player: PlayerSlot) -> bool;
    fn in_class_12(&mut self, player: PlayerSlot) -> bool;
    fn clockwork_fits_at(&mut self, position: &Vec3) -> bool;
    fn in_state_traits_100000(&mut self, player: PlayerSlot) -> bool;
    fn in_class_13(&mut self, player: PlayerSlot) -> bool;
    fn drone_mode_is_9(&mut self, player: PlayerSlot) -> bool;
    fn resting_for_sub_game(&mut self, player: PlayerSlot) -> bool;
    fn in_class_8(&mut self, player: PlayerSlot) -> bool;
    fn shoes_worn(&mut self, player: PlayerSlot) -> i32;
    fn in_class_e(&mut self, player: PlayerSlot) -> bool;
    fn not_fully_invulnerable(&mut self, player: PlayerSlot) -> bool;
    fn has_egg_kind_7(&mut self, player: PlayerSlot) -> bool;
    fn drone_mode_is_e(&mut self, player: PlayerSlot) -> bool;
    fn offers_item_at_height(
        &mut self,
        player: PlayerSlot,
        position: &Vec3,
        radius: f32,
        tolerance: f32,
        item: i32,
        receiver: MarkerId,
    ) -> bool;
    fn on_floor_or_flag_26(&mut self, player: PlayerSlot) -> bool;
    fn clear_model_word_84(&mut self, player: PlayerSlot);
    fn learn_ability(&mut self, ability: AbilityId);
    fn become_transformation(&mut self, player: PlayerSlot, transformation: TransformationId);
    fn enter_spline_camera(&mut self, player: PlayerSlot, enter: i32);
    fn set_egg_block(&mut self, player: PlayerSlot, allowed: i32);
    fn set_ideal_rotation(&mut self, player: PlayerSlot, rotation: &Vec3);
    fn main_player_change_health(&mut self, delta: i32);
    fn main_player_lose_health(&mut self);
    fn main_player_gain_health(&mut self);
    fn show_health_display(&mut self, show: i32);
    fn main_player_health(&mut self) -> i32;
    fn main_player_max_health(&mut self) -> i32;
    fn set_main_player_health(&mut self, value: i32);
    fn main_player_locked(&mut self) -> bool;
    fn drone_walk_sequence(
        &mut self,
        target: &Vec3,
        pace: WalkPace,
        hook: Option<ArrivalHook<Self>>,
        argument: i32,
    );
    /// `func_800903D0`. `main_player_throw_from` with two literal floats (P).
    fn main_player_throw_default(&mut self, point: &Vec3) -> bool;
    /// `func_800F6C1C`.
    fn state_has_interrupt_hook(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F7F98` (the by-slot form; 4c's `set_input_frozen` is the main player's).
    fn set_input_frozen_of(&mut self, player: PlayerSlot, frozen: bool);
    /// `func_800F49A8`, `func_800F4A00` (4c-3: `Drone::set_byte_04`, `set_byte_05`).
    fn set_drone_byte_04(&mut self, player: PlayerSlot, value: u8);
    fn set_drone_byte_05(&mut self, player: PlayerSlot, value: u8);
    /// `func_800F49D4` (4c-3: `Drone::set_on_arrival`).
    fn set_drone_on_arrival(
        &mut self,
        player: PlayerSlot,
        hook: Option<ArrivalHook<Self>>,
        argument: i32,
    );
    /// `func_800F5378` (4a-1's controller).
    fn animation_of(&mut self, player: PlayerSlot) -> AnimControllerRef;
    /// `func_800F554C` (4c-5: `PlayerModel::scale`; P2-72).
    fn model_scale_of(&mut self, player: PlayerSlot) -> f32;
    /// `func_800F586C` (4b: the world-bounds block's two points).
    fn bounds_points_of(&mut self, player: PlayerSlot) -> (Vec3, Vec3);
    /// `func_800F5D44` (4c-2: the common state's vector +0x18).
    fn common_vector_of(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_800F6E80` (4c-2: the common state's byte +0x3C).
    fn common_byte_3c_of(&mut self, player: PlayerSlot) -> u8;
    /// `func_800F693C` (4c-3: `Player::in_first_person_class`).
    fn in_first_person_class_of(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F71D4` (4c-2: `Player::water_byte_1`).
    fn water_byte_of(&mut self, player: PlayerSlot) -> u8;
    /// `func_800F6388`, `func_800F63E0`, `func_800F640C` (4c-6: the items of `func_8008F788`, `F854`, `F828`).
    fn item_word(&mut self, player: PlayerSlot, item: i32) -> i32;
    fn show_item(&mut self, player: PlayerSlot, item: i32);
    fn item_count(&mut self, player: PlayerSlot, item: i32) -> i32;
    /// `func_800F7F50` (4c-4: `ClimbTarget::offer`): offers a pole to climb.
    #[doc(alias = "func_800F7F50")]
    fn offer_climb(
        &mut self,
        player: PlayerSlot,
        bottom: &Vec3,
        top: &Vec3,
        radius: f32,
        first: i32,
        second: i32,
    );
    /// `func_800F7F00` (4c-4: `ClimbTarget::offer_with`): offers a wall to climb, with the
    /// direction it faces.
    #[doc(alias = "func_800F7F00")]
    #[allow(clippy::too_many_arguments)] // the original's own seven arguments and the player
    fn offer_climb_at(
        &mut self,
        player: PlayerSlot,
        bottom: &Vec3,
        top: &Vec3,
        radius: f32,
        first: i32,
        second: i32,
        facing: f32,
    );
    /// `func_800F8150`, `func_800F817C` (4c-5: the model bytes +0x17, +0x18).
    fn set_model_banjo_alone(&mut self, player: PlayerSlot, value: u8);
    fn set_model_shown_in_own_view(&mut self, player: PlayerSlot, value: u8);
    /// `func_800F81D4` (4c-6: `FirstPerson::set_fixed_angles`; P2-76).
    fn set_fixed_angles_of(&mut self, player: PlayerSlot, value: &Vec3);
    /// `func_800F822C` (4c-5: `Carry::set_offsets`).
    fn set_carry_offsets(&mut self, player: PlayerSlot, height: f32, second: f32);
    /// `func_800F838C` (4c-6: the item of `func_8008F748`, a hand-over at a prop).
    fn move_to_prop(&mut self, player: PlayerSlot);
    /// `func_8008F8B0`, `func_8008F8D8`, `func_8008F904`, `func_8008F938`, `func_8008F964`.
    fn main_player_reset_drone_walk(&mut self);
    fn main_player_set_drone_byte_04(&mut self, value: u8);
    fn main_player_set_drone_on_arrival(&mut self, hook: Option<ArrivalHook<Self>>, argument: i32);
    fn main_player_set_drone_byte_05(&mut self, value: u8);
    fn main_player_retarget_walk(&mut self, target: &Vec3);
    /// `func_8008F990`, `func_8008F9C4`, `func_8008F9F8`.
    fn main_player_walk_to(&mut self, target: &Vec3, pace: WalkPace);
    /// `func_8008FA2C`, `func_8008FA60`.
    fn main_player_can_talk(&mut self, transformations: TransformationMask, classes: u32) -> bool;
    fn main_player_can_talk_on_button(
        &mut self,
        transformations: TransformationMask,
        classes: u32,
    ) -> bool;
    /// `func_8008FA94`, `func_8008FAC8`, `func_8008FB10`; whether it pushed.
    fn main_player_push_out_of_box(&mut self, min: &Vec3, max: &Vec3) -> bool;
    fn main_player_push_out_of_centred_box(
        &mut self,
        centre: &Vec3,
        half_x: f32,
        half_y: f32,
        half_z: f32,
    ) -> bool;
    fn main_player_push_out_of_cylinder(
        &mut self,
        centre: &Vec3,
        top: f32,
        bottom: f32,
        radius: f32,
    ) -> bool;
    /// `func_8008FC9C`, `func_8008FCC8`, `func_8008FCF4`, `func_8008FD20`.
    fn main_player_rest_and_lock(&mut self, lock: ControlLock);
    fn main_player_attack_on(&mut self, target: Option<MarkerId>) -> AttackKind;
    fn main_player_touch_attack(&mut self) -> AttackKind;
    fn main_player_animation(&mut self) -> AnimControllerRef;
    /// `func_8008FD70`, `func_8008FDC4`.
    fn main_player_transformation_mask(&mut self) -> TransformationMask;
    fn main_player_floor_flags(&mut self) -> u32;
    /// `func_8008FEF0`, `func_8008FF18`, `func_8008FF40`, `func_8008FF94`, `func_8008FFBC`, `func_80090010`.
    fn main_player_pitch(&mut self) -> f32;
    fn main_player_control_lock(&mut self) -> ControlLock;
    fn main_player_rotation(&mut self) -> Vec3;
    fn main_player_medium_class(&mut self) -> MediumClass;
    fn main_player_velocity(&mut self) -> Vec3;
    fn main_player_yaw(&mut self) -> f32;
    /// `func_80090080`, `func_800900D0`.
    fn main_player_take_talk_button(&mut self) -> bool;
    fn main_player_use_held_item(&mut self, item: i32);
    /// `func_80090178`, `func_800901CC`, `func_80090248`, `func_80090270`.
    fn main_player_has_transformation_in(&mut self, transformations: TransformationMask) -> bool;
    fn main_player_faces_away_from(&mut self, target: &Vec3, tolerance: f32) -> bool;
    fn main_player_stable(&mut self) -> bool;
    fn main_player_busy(&mut self) -> bool;
    /// `func_8009032C`.
    fn main_player_learn_ability(&mut self, ability: AbilityId);
    /// `func_80090434`, `func_80090460`, `func_80090494`.
    fn main_player_hit(&mut self, kind: i32, from: HitSource<'_>) -> bool;
    /// `func_800904C8`, `func_800904F4`, `func_8009055C`, `func_80090590`.
    fn main_player_send_interrupt(&mut self, interrupt: InterruptId) -> InterruptReply;
    fn main_player_send_interrupt_from(
        &mut self,
        interrupt: InterruptId,
        marker: Option<MarkerId>,
    ) -> InterruptReply;
    fn main_player_send_interrupt_with_word(
        &mut self,
        interrupt: InterruptId,
        word: i32,
    ) -> InterruptReply;
    fn main_player_send_interrupt_at(
        &mut self,
        interrupt: InterruptId,
        position: &Vec3,
    ) -> InterruptReply;
    /// `func_80090684`, `func_800906B0`, `func_800906DC`, `func_80090734`.
    fn main_player_set_held(&mut self, held: i32);
    fn main_player_place(&mut self, position: &Vec3);
    fn main_player_set_rotation(&mut self, rotation: &Vec3);
    fn main_player_set_control_lock_at(&mut self, lock: ControlLock, target: Option<&Vec3>);
    /// `func_80090794`, `func_800907C0`, `func_800907EC`, `func_80090840`, `func_8009086C`.
    fn main_player_next_position(&mut self) -> Vec3;
    fn main_player_move_to(&mut self, position: &Vec3);
    fn main_player_transform(&mut self, transformation: TransformationId) -> bool;
    fn main_player_set_lock_target(&mut self, target: Option<&Vec3>);
    fn main_player_set_model_banjo_alone(&mut self, value: u8);
    /// The facing of the player (`func_800F5B38`, which asks `func_800F3E84`
    /// of the record); the 4b plan's `player_facing_of`.
    fn player_facing_of(&mut self, slot: PlayerSlot) -> Vec3;
    /// Copies out the two camera blocks of a player's record (`func_800F53D0`):
    /// the region tracker (Player+0x2C) and the camera control (Player+0x38).
    /// The blocks are fields of 4c's `Player` (owner 4c-1 `Players`) whose types
    /// 4b owns; `g3/player_control.md` section 3: "4c copies the blocks out and
    /// back". Added by `k1b_camera_b` (D-4b-5, D-4b-8) for `report_distance`
    /// (`g3/dynamic.md` F17), which hands them to `set_zoom_from_distance`.
    fn player_camera_blocks(
        &mut self,
        slot: PlayerSlot,
    ) -> (
        crate::subsystems::camera::region_tracker::RegionTracker,
        crate::subsystems::camera::player_control::PlayerCameraControl,
    );
    /// Copies the camera control block back into the player's record
    /// (`func_800F53D0`, Player+0x38), after `player_camera_blocks` lent it.
    /// Added by `k1b_camera_b` (D-4b-5, D-4b-8) for `report_distance`.
    fn store_player_camera_control(
        &mut self,
        slot: PlayerSlot,
        control: crate::subsystems::camera::player_control::PlayerCameraControl,
    );
}
