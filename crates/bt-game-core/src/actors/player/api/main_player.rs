//! The interface's functions on the main player, each its by-slot callee with the main player's slot.
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g1/api_main_player.md` fills it in
//! its own step. Wave 4c's step K0-E ports the four that K0-a deferred for want of a constructible
//! roster, each the main player's slot (`func_800F54E4`) and one read of its player:
//! [`main_player_transformation`] (`func_8008FD48`), [`player_position`] (`func_8008FE68`),
//! [`main_player_rotation`] (`func_8008FF40`) and [`main_player_yaw`] (`func_80090010`). The rest
//! of the unit (the other 83 functions of `core2/1E691A0.c`) is ported by the step "rest of
//! g1/api_main_player".
//!
//! Equivalence decisions:
//! - Two kinds of function, by the level of the by-slot callee (plan §1). A *level 3* function
//!   reads or writes a block of the main player's record that the port owns
//!   ([`PlayersState`]): the main player's slot is the roster's
//!   ([`Players::main`](crate::actors::player::Players::main)), and the by-slot item is the
//!   block's method or the by-slot function of `api::queries`, `api::actions`, `api::state`.
//!   A *level 4* function goes through the service trait that owns the by-slot item
//!   ([`PlayerWorld`], [`StateMachineWorld`], [`AbilitiesWorld`], [`VitalsWorld`], [`LifecycleWorld`],
//!   [`PlayerInputWorld`], [`UiWorld`] and the narrow [`BySlotWorld`] added by this step); the main
//!   player's slot is [`PartyWorld::main_player`] (`func_800F54E4`), looked up first, as the original's stub log
//!   has it (plan §7).
//! - The main player's slot may be [`PlayerSlot::NONE`](crate::actors::player::PlayerSlot::NONE)
//!   before the first player: a level 4 function hands the slot on (the by-slot item reads the word
//!   before the roster, as the oracle does: Q-4c1-3, P1-21); a level 3 function reads the
//!   roster through [`PlayersState::player`], which panics for an empty slot (plan
//!   `party_roster.md` C8), except where the by-slot item tests for the player itself
//!   ([`main_player_state_timer`], [`main_player_present`]).
//! - The by-slot wrappers are merged with their callee (INTERFACE §5.4.2), and wrappers with the
//!   same callee and a different K&R view of the arguments are one function: `main_player_walk_to`
//!   (three originals, by the pace), `main_player_hit` (three originals, by the source of the hit).
//! - `func_800F5B38` (the rotation) calls `func_800F3E84`, which the queries' step ports as
//!   `Player::rotation`; until it is on main this module reads the three angles itself, in that
//!   function's order (pitch, yaw, roll).

use super::PlayerWorld;
use super::actions;
use super::queries;
use super::state;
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
use crate::actors::player::PlayersState;
use crate::actors::player::TransformationId;
use crate::actors::player::TransformationMask;
use crate::actors::player::abilities::AbilitiesWorld;
use crate::actors::player::appearance::AppearanceWorld;
use crate::actors::player::appearance::animation::AnimControllerRef;
use crate::actors::player::input::PlayerInputWorld;
use crate::actors::player::lifecycle::LifecycleWorld;
use crate::actors::player::party::PartyWorld;
use crate::actors::player::state_machine::HitSource;
use crate::actors::player::state_machine::StateMachineWorld;
use crate::actors::player::state_machine::StateTableWorld;
use crate::actors::player::state_machine::WalkPace;
use crate::actors::player::state_machine::drone::ArrivalHook;
use crate::actors::player::vitals::VitalsWorld;
use crate::subsystems::camera::CameraRef;
use crate::subsystems::ui::UiWorld;
use crate::world::spatial::SurfaceFlags;
use bt_core::math::vec3::Vec3;

/// The speed of the default throw (`0x44520000`).
const THROW_SPEED: f32 = 840.0;
/// The fall speed of the default throw (`0xC4BB8000`).
const THROW_FALL: f32 = -1500.0;

/// The main player's transformation.
#[doc(alias = "func_8008FD48")]
pub fn main_player_transformation<W: PlayersState>(world: &W) -> TransformationId {
    world.player(world.players().main()).common.transformation()
}

/// Where the main player is.
#[doc(alias = "func_8008FE68")]
pub fn player_position<W: PlayersState>(world: &W) -> Vec3 {
    world.player(world.players().main()).position.get()
}

/// The main player's pitch, yaw and roll.
#[doc(alias = "func_8008FF40")]
pub fn main_player_rotation<W: PlayersState>(world: &W) -> Vec3 {
    let player = world.player(world.players().main());
    Vec3::new(player.pitch.get(), player.yaw.get(), player.roll.get())
}

/// The main player's yaw.
#[doc(alias = "func_80090010")]
pub fn main_player_yaw<W: PlayersState>(world: &W) -> f32 {
    world.player(world.players().main()).yaw.get()
}

/// The by-slot items of the unit that no service trait declares (D-4b-5): a narrow trait, one
/// required method each, which a test world (and wave 5's world) answers with the owner's body.
pub trait BySlotWorld {
    /// `func_800F497C`, `_badrone_entrypoint_5` (4c-3: `Drone`). Ends the player's drone walk.
    fn reset_drone_walk_of(&mut self, player: PlayerSlot);
    /// `func_800F58A0`, `_bswalk_entrypoint_0` (4c-3: the walk state's entry point). One step of
    /// the player's walk.
    fn walk_step_of(&mut self, player: PlayerSlot);
    /// `func_800F8200`, `func_800F4524` (4c-2: the lifecycle's `in_transition` word). Stores what
    /// the player is held by.
    fn set_held_of(&mut self, player: PlayerSlot, held: i32);
    /// `func_800F5704` (rest of g1/api_by_slot, layer L8). The actor id of what the player
    /// carries; 0 for nothing.
    fn held_item_of(&mut self, player: PlayerSlot) -> i32;
    /// `func_800F7200` (rest of g1/api_by_slot, layer L8). Whether the player, within `radius` of
    /// the point (a negative radius: anywhere), hands the item to the receiver.
    fn offers_item_of(
        &mut self,
        player: PlayerSlot,
        position: &Vec3,
        radius: f32,
        item: i32,
        receiver: MarkerId,
    ) -> bool;
    /// `func_800F739C` (rest of g1/api_by_slot, layer L8). Teaches an ability; the original does
    /// not use the slot (it announces the ability: `func_800C7074`).
    fn learn_ability_of(&mut self, player: PlayerSlot, ability: AbilityId);
}

// ============================================================================= level 3

/// The mask bit of the main player's transformation.
#[doc(alias = "func_8008FD70")]
pub fn main_player_transformation_mask<W: PlayersState>(world: &W) -> TransformationMask {
    queries::transformation_mask_of(world, world.players().main())
}

/// The time left on one of the main player's state timers; 0 when no player is there.
#[doc(alias = "func_8008FD98")]
pub fn main_player_state_timer<W: PlayersState>(world: &W, timer: PlayerStateTimerId) -> f32 {
    world
        .players()
        .get(world.players().main())
        .map_or(0.0, |player| player.state_timers.get(timer))
}

/// The surface flags of the floor under the main player.
#[doc(alias = "func_8008FDC4")]
pub fn main_player_floor_flags<W: PlayersState>(world: &W) -> SurfaceFlags {
    world.player(world.players().main()).collision.floor_flags()
}

/// The marker of what the main player carries.
#[doc(alias = "func_8008FDEC")]
pub fn held_item_marker<W: PlayersState>(world: &W) -> Option<MarkerId> {
    world.player(world.players().main()).carry.held()
}

/// The main player's pitch.
#[doc(alias = "func_8008FEF0")]
pub fn main_player_pitch<W: PlayersState>(world: &W) -> f32 {
    world.player(world.players().main()).pitch.get()
}

/// The control lock on top of the main player's stack.
#[doc(alias = "func_8008FF18")]
pub fn main_player_control_lock<W: PlayersState>(world: &W) -> ControlLock {
    world.player(world.players().main()).control_locks.top()
}

/// The main player's velocity.
#[doc(alias = "func_8008FFBC")]
pub fn main_player_velocity<W: PlayersState>(world: &W) -> Vec3 {
    world.player(world.players().main()).physics.velocity()
}

/// Locks the main player's talk button for a frame; answers `true`.
#[doc(alias = "func_80090080")]
pub fn main_player_take_talk_button<W: PlayersState>(world: &mut W) -> bool {
    let main = world.players().main();
    actions::take_talk_button(world, main)
}

/// Whether the main player is in play, as the player's word (0 for an empty slot).
#[doc(alias = "func_80090128")]
pub fn main_player_present<W: PlayersState>(world: &W) -> i32 {
    queries::is_present(world, world.players().main())
}

/// Whether the main player's transformation is one of the mask.
#[doc(alias = "func_80090178")]
pub fn main_player_has_transformation_in<W: PlayersState>(
    world: &W,
    transformations: TransformationMask,
) -> bool {
    main_player_transformation_mask(world).0 & transformations.0 != 0
}

/// The question the original answers with 0 whatever the player.
#[doc(alias = "func_800901A4")]
pub fn main_player_false_query() -> bool {
    false
}

/// Whether the main player's state has an interrupt hook.
#[doc(alias = "func_80090220")]
pub fn main_player_has_interrupt_hook<W: PlayersState + StateTableWorld>(world: &mut W) -> bool {
    let main = world.players().main();
    state::state_has_interrupt_hook(world, main)
}

/// Whether the main player stands firm and does not move up.
#[doc(alias = "func_80090248")]
pub fn main_player_stable<W: PlayersState>(world: &W) -> bool {
    world.player(world.players().main()).is_stable()
}

/// Whether a control lock is on the main player.
#[doc(alias = "func_80090298")]
pub fn main_player_locked<W: PlayersState>(world: &W) -> bool {
    main_player_control_lock(world) != ControlLock::NONE
}

/// Whether the main player's invulnerability is anything but the full one.
#[doc(alias = "func_800902BC")]
pub fn main_player_not_fully_invulnerable<W: PlayersState>(world: &W) -> bool {
    world.player(world.players().main()).invulnerability.state() != 3
}

/// Starts one of the main player's state timers.
#[doc(alias = "func_80090624")]
pub fn main_player_set_state_timer<W: PlayersState>(
    world: &mut W,
    timer: PlayerStateTimerId,
    time: f32,
) {
    let main = world.players().main();
    world.player_mut(main).state_timers.set(timer, time);
}

/// Where the main player will be once its pending displacement is applied.
#[doc(alias = "func_80090794")]
pub fn main_player_next_position<W: PlayersState>(world: &W) -> Vec3 {
    world.player(world.players().main()).next_position()
}

/// Sets the target of the main player's top control lock.
#[doc(alias = "func_80090840")]
pub fn main_player_set_lock_target<W: PlayersState>(world: &mut W, target: Option<&Vec3>) {
    let main = world.players().main();
    world.player_mut(main).control_locks.set_target(target);
}

// ============================================================================= level 4

/// Ends the main player's drone walk.
#[doc(alias = "func_8008F8B0")]
pub fn main_player_reset_drone_walk<W: PartyWorld + BySlotWorld>(world: &mut W) {
    let main = world.main_player();
    world.reset_drone_walk_of(main);
}

/// Sets the main player's drone byte 4.
#[doc(alias = "func_8008F8D8")]
pub fn main_player_set_drone_byte_04<W: PartyWorld + PlayerWorld>(world: &mut W, value: u8) {
    let main = world.main_player();
    world.set_drone_byte_04(main, value);
}

/// Sets what the main player's drone does on its arrival.
#[doc(alias = "func_8008F904")]
pub fn main_player_set_drone_on_arrival<W: PartyWorld + PlayerWorld>(
    world: &mut W,
    hook: Option<ArrivalHook<W>>,
    argument: i32,
) {
    let main = world.main_player();
    world.set_drone_on_arrival(main, hook, argument);
}

/// Sets the main player's drone byte 5.
#[doc(alias = "func_8008F938")]
pub fn main_player_set_drone_byte_05<W: PartyWorld + PlayerWorld>(world: &mut W, value: u8) {
    let main = world.main_player();
    world.set_drone_byte_05(main, value);
}

/// Aims the main player's walk at a new target.
#[doc(alias = "func_8008F964")]
pub fn main_player_retarget_walk<W: PartyWorld + StateMachineWorld>(world: &mut W, target: &Vec3) {
    let main = world.main_player();
    world.retarget_walk(main, target);
}

/// Makes the main player walk to a target, at a speed, in a time, or in a time given as speed.
#[doc(alias = "func_8008F990")]
#[doc(alias = "func_8008F9C4")]
#[doc(alias = "func_8008F9F8")]
pub fn main_player_walk_to<W: PartyWorld + StateMachineWorld>(
    world: &mut W,
    target: &Vec3,
    pace: WalkPace,
) {
    let main = world.main_player();
    world.walk_to(main, target, pace);
}

/// Whether the main player may talk: its transformation is in the mask and its class in the classes.
#[doc(alias = "func_8008FA2C")]
pub fn main_player_can_talk<W: PartyWorld + PlayerWorld>(
    world: &mut W,
    transformations: TransformationMask,
    classes: u32,
) -> bool {
    let main = world.main_player();
    world.can_talk(main, transformations, classes)
}

/// As [`main_player_can_talk`], for a talk started with the button.
#[doc(alias = "func_8008FA60")]
pub fn main_player_can_talk_on_button<W: PartyWorld + PlayerWorld>(
    world: &mut W,
    transformations: TransformationMask,
    classes: u32,
) -> bool {
    let main = world.main_player();
    world.can_talk_on_button(main, transformations, classes)
}

/// Pushes the main player out of a box.
#[doc(alias = "func_8008FA94")]
pub fn main_player_push_out_of_box<W: PartyWorld + PlayerWorld>(
    world: &mut W,
    min: &Vec3,
    max: &Vec3,
) {
    let main = world.main_player();
    world.push_out_of_box(main, min, max);
}

/// Pushes the main player out of a box given by its centre and half extents.
#[doc(alias = "func_8008FAC8")]
pub fn main_player_push_out_of_centred_box<W: PartyWorld + PlayerWorld>(
    world: &mut W,
    centre: &Vec3,
    half_x: f32,
    half_y: f32,
    half_z: f32,
) {
    let main = world.main_player();
    world.push_out_of_centred_box(main, centre, half_x, half_y, half_z);
}

/// Pushes the main player out of a cylinder.
#[doc(alias = "func_8008FB10")]
pub fn main_player_push_out_of_cylinder<W: PartyWorld + PlayerWorld>(
    world: &mut W,
    centre: &Vec3,
    top: f32,
    bottom: f32,
    radius: f32,
) {
    let main = world.main_player();
    world.push_out_of_cylinder(main, centre, top, bottom, radius);
}

/// Pushes the main player out of a sphere.
#[doc(alias = "func_8008FB58")]
pub fn push_main_player_out_of_sphere<W: PartyWorld + PlayerWorld>(
    world: &mut W,
    centre: &Vec3,
    height: f32,
    radius: f32,
) {
    let main = world.main_player();
    world.push_out_of_sphere(main, centre, height, radius);
}

/// Changes the main player's health by an amount (negative: damage).
#[doc(alias = "func_8008FB94")]
pub fn main_player_change_health<W: PartyWorld + PlayerWorld>(world: &mut W, delta: i32) {
    let main = world.main_player();
    world.change_health(main, delta);
}

/// Takes one point of health off the main player.
#[doc(alias = "func_8008FBC0")]
pub fn main_player_lose_health<W: PartyWorld + PlayerWorld>(world: &mut W) {
    main_player_change_health(world, -1);
}

/// Shows or hides the health display.
#[doc(alias = "func_8008FBE0")]
pub fn show_health_display<W: UiWorld>(world: &mut W, show: i32) {
    world.set_health_display(show);
}

/// The main player's health.
#[doc(alias = "func_8008FC00")]
pub fn main_player_health<W: PartyWorld + VitalsWorld>(world: &mut W) -> i32 {
    let main = world.main_player();
    world.health(main)
}

/// The main player's health at the most.
#[doc(alias = "func_8008FC28")]
pub fn main_player_max_health<W: PartyWorld + VitalsWorld>(world: &mut W) -> i32 {
    let main = world.main_player();
    world.max_health(main)
}

/// Gives the main player one point of health.
#[doc(alias = "func_8008FC50")]
pub fn main_player_gain_health<W: PartyWorld + PlayerWorld>(world: &mut W) {
    main_player_change_health(world, 1);
}

/// Sets the main player's health.
#[doc(alias = "func_8008FC70")]
pub fn set_main_player_health<W: PartyWorld + VitalsWorld>(world: &mut W, value: i32) {
    let main = world.main_player();
    world.set_health(main, value);
}

/// Lets the main player rest and locks its control.
#[doc(alias = "func_8008FC9C")]
pub fn main_player_rest_and_lock<W: PartyWorld + StateMachineWorld>(
    world: &mut W,
    lock: ControlLock,
) {
    let main = world.main_player();
    world.rest_and_lock(main, lock);
}

/// What the main player's attack touches.
#[doc(alias = "func_8008FCC8")]
pub fn main_player_attack_on<W: PartyWorld + PlayerWorld>(
    world: &mut W,
    target: Option<MarkerId>,
) -> AttackKind {
    let main = world.main_player();
    world.attack_on(main, target)
}

/// The attack the main player's touch makes.
#[doc(alias = "func_8008FCF4")]
pub fn main_player_touch_attack<W: PartyWorld + AbilitiesWorld>(world: &mut W) -> AttackKind {
    let main = world.main_player();
    world.touch_attack(main)
}

/// The main player's animation controller.
#[doc(alias = "func_8008FD20")]
pub fn main_player_animation<W: PartyWorld + PlayerWorld>(world: &mut W) -> AnimControllerRef {
    let main = world.main_player();
    world.animation_of(main)
}

/// The actor id of what the main player carries; 0 for nothing.
#[doc(alias = "func_8008FE14")]
pub fn held_item<W: PartyWorld + BySlotWorld>(world: &mut W) -> i32 {
    let main = world.main_player();
    world.held_item_of(main)
}

/// Where the main player's first hit sphere is, and its radius.
#[doc(alias = "func_8008FE3C")]
pub fn main_player_hit_sphere<W: PartyWorld + PlayerWorld>(world: &mut W) -> (Vec3, f32) {
    let main = world.main_player();
    world.first_hit_sphere(main)
}

/// One of the main player's anchors.
#[doc(alias = "func_8008FE94")]
pub fn main_player_anchor<W: PartyWorld + PlayerWorld>(world: &mut W, anchor: AnchorId) -> Vec3 {
    let main = world.main_player();
    world.anchor_position(main, anchor)
}

/// One step of the main player's walk.
#[doc(alias = "func_8008FEC8")]
pub fn main_player_walk_step<W: PartyWorld + BySlotWorld>(world: &mut W) {
    let main = world.main_player();
    world.walk_step_of(main);
}

/// The main player's movement class.
#[doc(alias = "func_8008FF6C")]
pub fn main_player_movement_class<W: PartyWorld + LifecycleWorld>(world: &mut W) -> MovementClass {
    let main = world.main_player();
    world.movement_class(main)
}

/// The main player's medium class (in the air, under water).
#[doc(alias = "func_8008FF94")]
pub fn main_player_medium_class<W: PartyWorld + LifecycleWorld>(world: &mut W) -> MediumClass {
    let main = world.main_player();
    world.medium_class(main)
}

/// The main player's camera.
#[doc(alias = "func_8008FFE8")]
pub fn main_player_camera<W: PartyWorld + PlayerWorld>(world: &mut W) -> Option<CameraRef> {
    let main = world.main_player();
    world.camera_of(main)
}

/// Locks the main player's jump button.
#[doc(alias = "func_800900A8")]
pub fn main_player_lock_jump_button<W: PartyWorld + PlayerWorld>(world: &mut W) {
    let main = world.main_player();
    world.lock_jump_button(main);
}

/// Uses the item the main player holds.
#[doc(alias = "func_800900D0")]
pub fn main_player_use_held_item<W: PartyWorld + AbilitiesWorld>(world: &mut W, item: i32) {
    let main = world.main_player();
    world.use_held_item(main, item);
}

/// One word the main player's item table holds for an item.
#[doc(alias = "func_800900FC")]
pub fn main_player_item_word<W: PartyWorld + PlayerWorld>(world: &mut W, item: i32) -> i32 {
    let main = world.main_player();
    world.item_word(main, item)
}

/// Whether the actors may notice the main player, as the word.
#[doc(alias = "func_80090150")]
pub fn main_player_noticeable<W: PartyWorld + PlayerWorld>(world: &mut W) -> i32 {
    let main = world.main_player();
    i32::from(world.is_noticeable(main))
}

/// Whether the main player faces away from a target within a tolerance.
#[doc(alias = "func_800901CC")]
pub fn main_player_faces_away_from<W: PartyWorld + PlayerInputWorld>(
    world: &mut W,
    target: &Vec3,
    tolerance: f32,
) -> bool {
    let main = world.main_player();
    world.faces_away_from(main, target, tolerance)
}

/// The number of players.
#[doc(alias = "func_80090200")]
pub fn player_count<W: PartyWorld>(world: &mut W) -> i32 {
    world.player_count()
}

/// Whether the main player is busy.
#[doc(alias = "func_80090270")]
pub fn main_player_busy<W: PartyWorld + PlayerWorld>(world: &mut W) -> bool {
    let main = world.main_player();
    world.is_busy(main)
}

/// Whether the main player, within `radius` of the point (a negative radius: anywhere), hands the
/// item to the receiver.
#[doc(alias = "func_800902E4")]
pub fn offers_item<W: PartyWorld + BySlotWorld>(
    world: &mut W,
    position: &Vec3,
    radius: f32,
    item: i32,
    receiver: MarkerId,
) -> bool {
    let main = world.main_player();
    world.offers_item_of(main, position, radius, item, receiver)
}

/// Teaches the main player an ability (the original asks for the main player's slot and does not
/// use it).
#[doc(alias = "func_8009032C")]
pub fn main_player_learn_ability<W: PartyWorld + BySlotWorld>(world: &mut W, ability: AbilityId) {
    let main = world.main_player();
    world.learn_ability_of(main, ability);
}

/// Resets the main player's drone walk, sets what it does on arrival and has it walk to a target
/// in a time.
#[doc(alias = "func_80090358")]
pub fn main_player_drone_walk_sequence<
    W: PartyWorld + PlayerWorld + StateMachineWorld + BySlotWorld,
>(
    world: &mut W,
    target: &Vec3,
    duration: f32,
    hook: Option<ArrivalHook<W>>,
    argument: i32,
) {
    main_player_reset_drone_walk(world);
    main_player_set_drone_on_arrival(world, hook, argument);
    main_player_walk_to(world, target, WalkPace::Duration(duration));
}

/// Pushes the main player: the push interrupt with the force and the point it comes from.
#[doc(alias = "func_8009039C")]
pub fn main_player_push<W: PartyWorld + StateMachineWorld>(
    world: &mut W,
    kind: i32,
    from: HitSource<'_>,
) -> bool {
    let main = world.main_player();
    world.push(main, kind, from)
}

/// Hits the main player: by the three originals, from nowhere (side 1), from a marker, from a point.
#[doc(alias = "func_80090434")]
#[doc(alias = "func_80090460")]
#[doc(alias = "func_80090494")]
pub fn main_player_hit<W: PartyWorld + StateMachineWorld>(
    world: &mut W,
    kind: i32,
    from: HitSource<'_>,
) -> bool {
    if let HitSource::Unlocated { side } = from {
        assert_eq!(
            side, 1,
            "the original hits from nowhere with the side 1 only, not {side}"
        );
    }
    let main = world.main_player();
    world.hit(main, kind, from)
}

/// Sends the main player an interrupt.
#[doc(alias = "func_800904C8")]
pub fn main_player_send_interrupt<W: PartyWorld + StateMachineWorld>(
    world: &mut W,
    interrupt: InterruptId,
) -> InterruptReply {
    let main = world.main_player();
    world.send_interrupt(main, interrupt)
}

/// Sends the main player an interrupt from a marker.
#[doc(alias = "func_800904F4")]
pub fn main_player_send_interrupt_from<W: PartyWorld + StateMachineWorld>(
    world: &mut W,
    interrupt: InterruptId,
    marker: Option<MarkerId>,
) -> InterruptReply {
    let main = world.main_player();
    world.send_interrupt_from(main, interrupt, marker)
}

/// Sends the main player an interrupt with a value.
#[doc(alias = "func_80090528")]
pub fn main_player_send_interrupt_with_value<W: PartyWorld + StateMachineWorld>(
    world: &mut W,
    interrupt: InterruptId,
    value: f32,
) -> InterruptReply {
    let main = world.main_player();
    world.send_interrupt_with_value(main, interrupt, value)
}

/// Sends the main player an interrupt with a word.
#[doc(alias = "func_8009055C")]
pub fn main_player_send_interrupt_with_word<W: PartyWorld + StateMachineWorld>(
    world: &mut W,
    interrupt: InterruptId,
    word: i32,
) -> InterruptReply {
    let main = world.main_player();
    world.send_interrupt_with_word(main, interrupt, word)
}

/// Sends the main player an interrupt with a position.
#[doc(alias = "func_80090590")]
pub fn main_player_send_interrupt_at<W: PartyWorld + StateMachineWorld>(
    world: &mut W,
    interrupt: InterruptId,
    position: &Vec3,
) -> InterruptReply {
    let main = world.main_player();
    world.send_interrupt_at(main, interrupt, position)
}

/// Sends the main player the interrupt 0x48 with a marker and a word.
#[doc(alias = "func_800905C4")]
pub fn main_player_interrupt_48<W: PartyWorld + StateMachineWorld>(
    world: &mut W,
    marker: Option<MarkerId>,
    word: i32,
) -> bool {
    let main = world.main_player();
    world.interrupt_48(main, marker, word)
}

/// Freezes or frees the main player's buttons and stick (the word is only tested).
#[doc(alias = "func_80090658")]
pub fn set_input_frozen<W: PartyWorld + PlayerWorld>(world: &mut W, frozen: bool) {
    let main = world.main_player();
    world.set_input_frozen_of(main, frozen);
}

/// Sets what holds the main player.
#[doc(alias = "func_80090684")]
pub fn main_player_set_held<W: PartyWorld + BySlotWorld>(world: &mut W, held: i32) {
    let main = world.main_player();
    world.set_held_of(main, held);
}

/// Puts the main player at a position.
#[doc(alias = "func_800906B0")]
pub fn main_player_place<W: PartyWorld + PlayerWorld>(world: &mut W, position: &Vec3) {
    let main = world.main_player();
    world.place(main, position);
}

/// Turns the main player to a rotation.
#[doc(alias = "func_800906DC")]
pub fn main_player_set_rotation<W: PartyWorld + PlayerWorld>(world: &mut W, rotation: &Vec3) {
    let main = world.main_player();
    world.set_rotation(main, rotation);
}

/// Locks the main player's control.
#[doc(alias = "func_80090708")]
pub fn set_main_player_control_lock<W: PartyWorld + PlayerWorld>(world: &mut W, lock: ControlLock) {
    let main = world.main_player();
    world.set_control_lock(main, lock);
}

/// Locks the main player's control with a target.
#[doc(alias = "func_80090734")]
pub fn main_player_set_control_lock_at<W: PartyWorld + PlayerWorld>(
    world: &mut W,
    lock: ControlLock,
    target: Option<&Vec3>,
) {
    let main = world.main_player();
    world.set_control_lock_at(main, lock, target);
}

/// Makes the main player's next move lead to a point.
#[doc(alias = "func_800907C0")]
pub fn main_player_move_to<W: PartyWorld + PlayerWorld>(world: &mut W, position: &Vec3) {
    let main = world.main_player();
    world.move_to(main, position);
}

/// Changes the main player into a transformation.
#[doc(alias = "func_800907EC")]
pub fn main_player_transform<W: PartyWorld + StateMachineWorld>(
    world: &mut W,
    transformation: TransformationId,
) -> bool {
    let main = world.main_player();
    world.transform(main, transformation)
}

/// Whether the main player's carried item is ready, and the interrupt 0x16 is accepted.
#[doc(alias = "func_80090818")]
pub fn main_player_held_item_ready<W: PartyWorld + StateMachineWorld>(world: &mut W) -> bool {
    let main = world.main_player();
    world.held_item_ready_of(main)
}

/// Makes the main player's model show Banjo alone (or not).
#[doc(alias = "func_8009086C")]
pub fn main_player_set_model_banjo_alone<W: PartyWorld + PlayerWorld>(world: &mut W, value: u8) {
    let main = world.main_player();
    world.set_model_banjo_alone(main, value);
}

/// Hands the main player's throw its target (the point the next throw aims at).
#[doc(alias = "func_80090768")]
pub fn hand_over_to<W: PlayersState>(world: &mut W, target: &Vec3) {
    let main = world.players().main();
    world.player_mut(main).common.set_throw_target(target);
}

/// Throws the main player away from a point, at a speed and a fall speed (the original passes the
/// two to the throw's interrupt 0x2D; "strong" stays false).
#[doc(alias = "func_800903F8")]
pub fn main_player_throw_from<W: PartyWorld + StateMachineWorld>(
    world: &mut W,
    point: &Vec3,
    speed: f32,
    fall: f32,
) -> bool {
    let main = world.main_player();
    world.throw_from(main, point, speed, fall, false)
}

/// Throws the main player away from a point with the two speeds the silo and the races use.
#[doc(alias = "func_800903D0")]
pub fn main_player_throw_default<W: PartyWorld + StateMachineWorld>(
    world: &mut W,
    point: &Vec3,
) -> bool {
    main_player_throw_from(world, point, THROW_SPEED, THROW_FALL)
}

/// Makes the main player a transformation and loads its model and animations.
#[doc(alias = "func_800905F8")]
pub fn main_player_become_transformation<W: PartyWorld + LifecycleWorld + AppearanceWorld>(
    world: &mut W,
    transformation: TransformationId,
) {
    let main = world.main_player();
    world.set_transformation(main, transformation);
    world.reload_model(main);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::player::Player;
    use crate::actors::player::PlayerSlot;
    use crate::actors::player::test_world::TestWorld;

    fn world_with_main(slot: i32) -> TestWorld {
        let mut world = TestWorld::default();
        let players = world.players_mut();
        players.slots[slot as usize] = Some(Box::new(Player::new(PlayerSlot(slot))));
        players.set_main(PlayerSlot(slot));
        world
    }

    #[test]
    fn the_four_read_the_main_players_blocks() {
        let mut world = world_with_main(3);
        world.players.slots[0] = Some(Box::new(Player::new(PlayerSlot(0))));
        let main = world.player_mut(PlayerSlot(3));
        main.common.transformation = TransformationId::KAZOOIE;
        main.position.current = Vec3::new(1.0, 2.0, 3.0);
        main.pitch.angle = 10.0;
        main.yaw.angle = 20.0;
        main.roll.angle = 30.0;
        assert_eq!(
            main_player_transformation(&world),
            TransformationId::KAZOOIE
        );
        assert_eq!(player_position(&world), Vec3::new(1.0, 2.0, 3.0));
        assert_eq!(main_player_rotation(&world), Vec3::new(10.0, 20.0, 30.0));
        assert_eq!(main_player_yaw(&world), 20.0);
    }

    #[test]
    fn another_slots_player_is_not_read() {
        let mut world = world_with_main(1);
        let other = Player::new(PlayerSlot(0));
        world.players.slots[0] = Some(Box::new(other));
        world.player_mut(PlayerSlot(0)).yaw.angle = 99.0;
        assert_eq!(main_player_yaw(&world), 0.0);
    }

    #[test]
    #[should_panic(expected = "holds no player")]
    fn without_a_player_in_the_main_slot_the_read_panics() {
        let mut world = TestWorld::default();
        world.players_mut().set_main(PlayerSlot(4));
        let _ = main_player_yaw(&world);
    }

    #[test]
    #[should_panic(expected = "outside the roster of eight")]
    fn with_no_main_slot_the_read_panics() {
        let mut world = TestWorld::default();
        world.players_mut().set_main(PlayerSlot::NONE);
        let _ = player_position(&world);
    }

    #[test]
    fn a_timer_started_through_the_wrapper_is_read_back() {
        let mut world = world_with_main(2);
        main_player_set_state_timer(&mut world, PlayerStateTimerId(3), 1.5);
        assert_eq!(main_player_state_timer(&world, PlayerStateTimerId(3)), 1.5);
        assert_eq!(main_player_state_timer(&world, PlayerStateTimerId(4)), 0.0);
    }

    #[test]
    fn an_empty_main_slot_has_no_timer_and_is_not_present() {
        let mut world = TestWorld::default();
        world.players_mut().set_main(PlayerSlot(4));
        assert_eq!(main_player_state_timer(&world, PlayerStateTimerId(0)), 0.0);
        assert_eq!(main_player_present(&world), 0);
    }

    #[test]
    fn the_transformation_mask_tells_which_masks_hold_the_main_player() {
        let mut world = world_with_main(0);
        world.player_mut(PlayerSlot(0)).common.transformation = TransformationId::KAZOOIE;
        let mask = main_player_transformation_mask(&world);
        assert!(main_player_has_transformation_in(&world, mask));
        assert!(!main_player_has_transformation_in(
            &world,
            TransformationMask(0)
        ));
        assert!(!main_player_false_query());
    }

    #[test]
    fn handing_over_stores_the_throw_target() {
        let mut world = world_with_main(5);
        hand_over_to(&mut world, &Vec3::new(4.0, 5.0, 6.0));
        assert_eq!(
            world.player(PlayerSlot(5)).common.throw_target,
            Vec3::new(4.0, 5.0, 6.0)
        );
    }

    #[test]
    fn the_lock_wrappers_see_the_top_request() {
        let mut world = world_with_main(1);
        assert!(!main_player_locked(&world));
        assert_eq!(main_player_control_lock(&world), ControlLock::NONE);
        world
            .player_mut(PlayerSlot(1))
            .control_locks
            .push(ControlLock::LOCKED);
        assert!(main_player_locked(&world));
        main_player_set_lock_target(&mut world, Some(&Vec3::new(1.0, 2.0, 3.0)));
        assert_eq!(main_player_control_lock(&world), ControlLock::LOCKED);
    }
}
