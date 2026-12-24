//! `su/baddie/dialog.c` (the approach and start of an actor's dialog): wave
//! 4a, group 3 (`g3/talk_control.md`), the part `dialog` of its rest.
//!
//! When an actor may talk to the player (the player in range and able to
//! talk, one or both facing the other, with or without the talk button),
//! the two data-driven "approach" dialogs that nearly every talking kind
//! uses, starting a dialog, and the four messages the dialog system sends
//! back to an actor. Ports all 25 functions of the TU: the tests
//! ([`player_in_talk_range`], [`can_talk`] and its facing variants, the
//! button variants, [`player_faces`], [`faces_player`], [`cancel_talk`],
//! [`dialog_may_start`]), the approach dialogs ([`approach`],
//! [`approach_by_form`], [`role_of_dialog`], [`DialogRole::is_for_own_form`],
//! [`resolve_dialog`], [`first_dialog_pending`], [`mark_first_dialog_held`])
//! and starting and answering ([`start_dialog`], [`send_dialog_message`]).
//! The plan's other two files of the kit, `item_exchange` and `joy`, are
//! another unit's.
//!
//! **Which original global became which field.**
//!
//! - The actor's `unk74_30`, "the talk latch", is bit 30 of the behaviour
//!   word ([`BehaviourFlags::talk_latched`](crate::actors::framework::flags::BehaviourFlags::talk_latched)): [`talk_once_per_visit`] arms
//!   and re-arms it, and the approaches use it as the once-per-actor mark of
//!   [`ApproachOptions::ONCE_PER_ACTOR`].
//! - The player's position is the sense's copy
//!   ([`PlayerSense::position`](crate::actors::framework::player_sense::PlayerSense::position),
//!   `func_8010D254`), taken at the frame's refresh; the range tests are the
//!   sense's too ([`PlayerSense::player_within`](crate::actors::framework::player_sense::PlayerSense::player_within) and
//!   [`PlayerSense::player_within_cylinder`](crate::actors::framework::player_sense::PlayerSense::player_within_cylinder)).
//! - The B button's hold count of pad 0 is read through
//!   [`EngineWorld::input`] (`bt_input`'s state, called directly).
//!
//! **Equivalence decisions.**
//!
//! - The original's two approach tables (`subaddiedialog_UnkStruct0`, 0x19
//!   bytes to its last field, and `UnkStruct2`, 0xF, plus the texts of
//!   `UnkStruct1`) are [`ApproachDialog`], [`ApproachRules`] and
//!   [`FormDialog`]; the adapter maps the layouts. `approach` (entry point 7)
//!   and `approach_by_form` (entry point 8) are the same procedure over the
//!   two tables, in a fixed order of up to three cases (the plan's §6). Each
//!   case is a private function; the cases that may not apply answer an
//!   `Attempt` (the case does not apply, or it ended the approach with an
//!   answer). The order of the up-calls is the original's at every use: the
//!   player's slot is asked anew for each test by `approach`; `approach_by_form`
//!   asks it once and keeps it for its tests (`cancel_talk` asks anew, as the
//!   original's does).
//! - `approach` and `approach_by_form` return an [`Option`]: `None` is the
//!   original's 0, "no dialog started". A dialog of id 0 that the dialog
//!   system takes is `Some(0)`, which the original's callers cannot tell from
//!   none either (the adapter maps both to 0).
//! - The four dialog messages (entry points 12 to 15) are one function with
//!   the message as a parameter ([`send_dialog_message`]): the originals are
//!   four copies that differ in the message. The plan makes each its own
//!   entry of the specification. The original has no `return` there; the
//!   reply of the send stays in the result register, and two callers read it
//!   (DECOMP_NOTES), so it is returned.
//! - [`DialogRole::is_for_own_form`] (entry point 10): the original falls off
//!   its end where the answer is false, and the result register holds 0
//!   there (assembly), so it answers false.
//! - [`first_dialog_pending`]: as the last, the original falls off its end
//!   where the flag is 0, with 0 in the result register.
//! - A game flag is passed as the original's `int`; the progress flag
//!   accessors take a [`GameFlag`], a halfword. Every caller passes a
//!   halfword of a table; a flag outside 0 to 0xFFFF panics (narrowed
//!   domain, see `game_flag`).
//! - The animation of the rules is group 1's [`play_animation`]; the
//!   world's type is `AnimationWorld + EngineWorld` for it, which
//!   [`ApproachWorld`] bundles.
//!
//! **Equivalence of the facing tests.** The angles the rules hold are
//! integers; the original converts them to `f32` for the comparison, and
//! the actor's yaw, a float, to an integer for the actor-facing test. The
//! conversion is [`truncate_to_i32`], which panics where the console stops
//! (a NaN or out-of-range yaw).

use crate::actors::framework::animation::playback::{AnimationIndex, play_animation};
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::messages::{Message, send_message, send_to_marker};
use crate::actors::framework::world::{
    ActorWorld, AnimationWorld, CutsceneWorld, EngineWorld, Framework, PlayerWorld, ProgressWorld,
};
use crate::actors::player::PlayerSlot;
use crate::actors::player::TransformationMask;
use crate::actors::player::party::PartyWorld;
use crate::subsystems::dialog::{DialogHooks, DialogId, DialogWorld};
use crate::subsystems::progress::GameFlag;
use bt_core::math::angle::{signed_angle_difference, yaw_between_points};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::abs_f32;
use bt_core::math::vec3::Vec3;
use bt_input::controller::Button;

/// The half height of the cylinder the range test uses without
/// [`TalkClasses::SPHERE_RANGE`].
pub const RANGE_HALF_HEIGHT: i32 = 150;

/// The pad the talk button is read from: the game's player's.
const TALK_PAD: usize = 0;

/// The hold count of the talk button (B) at the frame it was pressed.
const BUTTON_JUST_PRESSED: i32 = 1;

/// The transformations mask of "any form".
const ANY_TRANSFORMATION: TransformationMask = TransformationMask(u32::MAX);

/// The word a talk test passes to the player (`PlayerWorld::can_talk`):
/// which classes of talk the player must allow. Its low three bits also
/// choose the range test (O5: the word passes through).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TalkClasses(pub u32);

impl TalkClasses {
    /// Any of the low three bits: the range is a sphere, not a cylinder.
    pub const SPHERE_RANGE: TalkClasses = TalkClasses(0x7);
    /// The bit the approach rules add for [`ApproachOptions::SPHERE_RANGE`].
    pub const FIRST: TalkClasses = TalkClasses(0x1);
}

/// The options of approach rules (one byte; a mask, O2: the tests are bit
/// tests and every other bit passes unread).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ApproachOptions(pub u8);

impl ApproachOptions {
    /// The player's talk test is skipped on a walk-up.
    pub const SKIP_PLAYER_TEST: ApproachOptions = ApproachOptions(0x01);
    /// The player must face the actor.
    pub const PLAYER_MUST_FACE: ApproachOptions = ApproachOptions(0x02);
    /// The actor must face the player.
    pub const ACTOR_MUST_FACE: ApproachOptions = ApproachOptions(0x04);
    /// The repeat dialog gets no [`DIALOG_OPTIONS_REPEAT`] added.
    pub const PLAIN_REPEAT: ApproachOptions = ApproachOptions(0x08);
    /// The first dialog gets no [`DIALOG_OPTIONS_FIRST`] added.
    pub const PLAIN_FIRST: ApproachOptions = ApproachOptions(0x10);
    /// The range of a walk-up is a sphere ([`TalkClasses::FIRST`] is added
    /// to the classes of the range test).
    pub const SPHERE_RANGE: ApproachOptions = ApproachOptions(0x20);
    /// The held mark of the first dialog is the actor's latch, not a game
    /// flag.
    pub const ONCE_PER_ACTOR: ApproachOptions = ApproachOptions(0x40);

    /// Whether the bit of `option` is set.
    pub fn has(self, option: ApproachOptions) -> bool {
        self.0 & option.0 != 0
    }
}

/// The dialog options the approach adds to the first dialog (unless
/// [`ApproachOptions::PLAIN_FIRST`]).
pub const DIALOG_OPTIONS_FIRST: u32 = 2;
/// The dialog options the approach adds to the repeat dialog (unless
/// [`ApproachOptions::PLAIN_REPEAT`]).
pub const DIALOG_OPTIONS_REPEAT: u32 = 3;

/// What the approach dialogs of a kind have in common (the original's two
/// tables carry these fields in different places: `subaddiedialog_UnkStruct0`
/// and `subaddiedialog_UnkStruct2`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ApproachRules {
    /// The progress flag that marks the first dialog as held; 0 for none.
    pub first_flag: u16,
    /// The progress flag that marks the other-form dialog as held; 0 for
    /// none.
    pub other_form_flag: u16,
    /// The range of the talk, in game units.
    pub range: u16,
    /// Passed on to the dialog.
    pub dialog_argument: i16,
    /// The classes of talk the player must allow ([`TalkClasses`]).
    pub classes: u16,
    /// The options the dialog gets, with [`DIALOG_OPTIONS_FIRST`] or
    /// [`DIALOG_OPTIONS_REPEAT`] added.
    pub dialog_options: u16,
    /// The rules' options.
    pub options: ApproachOptions,
    /// The angle both facing tests allow, in degrees.
    pub facing_angle: u8,
    /// The animation the actor starts with the dialog; 0 for none.
    pub animation: u8,
}

/// A kind's approach dialog with fixed texts (`subaddiedialog_UnkStruct0`,
/// 0x19 bytes to its last field in the original).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ApproachDialog {
    /// What the dialogs have in common.
    pub rules: ApproachRules,
    /// The dialog of the first talk.
    pub first_dialog: u16,
    /// The dialog of every further talk.
    pub repeat_dialog: u16,
    /// The transformations the first and repeat dialogs are for; all ones
    /// for any.
    pub transformations: u32,
    /// The dialog for a player in another form; 0 for none.
    pub other_form_dialog: u16,
}

/// Which dialog of an approach a text is (a row's byte; O2: the tests are
/// comparisons, [`role_of_dialog`] hands a row's byte out as it is).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DialogRole(pub u8);

impl DialogRole {
    /// The row is no dialog of the approach.
    pub const NONE: DialogRole = DialogRole(0);
    /// The dialog of the first talk.
    pub const FIRST: DialogRole = DialogRole(1);
    /// The dialog of every further talk.
    pub const REPEAT: DialogRole = DialogRole(2);
    /// The dialog for a player in another form.
    pub const OTHER_FORM: DialogRole = DialogRole(3);

    /// Whether a role (as the original's `int`) is one of the player's own
    /// forms' dialogs: neither none nor the other form's.
    #[doc(alias = "subaddiedialog_entrypoint_10")]
    pub fn is_for_own_form(role: i32) -> bool {
        role != Self::NONE.0.into() && role != Self::OTHER_FORM.0.into()
    }
}

/// One row of a kind's table of texts by transformation
/// (`subaddiedialog_UnkStruct1`, 8 bytes).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FormDialog {
    /// The transformations the text is for.
    pub transformations: u32,
    /// The dialog; a negative value is resolved by the actor (message
    /// [`Message::RESOLVE_DIALOG`], see [`resolve_dialog`]).
    pub dialog: i16,
    /// Which dialog of the approach the text is.
    pub role: DialogRole,
}

/// The progress flag of a table's halfword, as the original's `int`.
///
/// # Panics
///
/// If the flag does not fit a halfword: the callers pass the halfwords of
/// their tables, and [`GameFlag`] is one (a narrowed domain; the original's
/// accessors answer for any `int`).
fn game_flag(flag: impl Into<i64>) -> GameFlag {
    let flag = u16::try_from(flag.into()).expect(
        "kit::talk: a progress flag outside 0 to 0xFFFF (the callers pass table halfwords)",
    );
    GameFlag(flag)
}

// ---- the tests ----

/// Whether the main player is in play and within `range` of `point`: a sphere
/// when any of the low three bits of the classes is set, else a cylinder of
/// [`RANGE_HALF_HEIGHT`] above and below the point.
#[doc(alias = "func_80800000_subaddiedialog")]
pub fn player_in_talk_range(
    framework: &Framework,
    point: &Vec3,
    range: i32,
    classes: TalkClasses,
) -> bool {
    if classes.0 & TalkClasses::SPHERE_RANGE.0 != 0 {
        framework.player_sense.player_within(point, range as u32)
    } else {
        framework.player_sense.player_within_cylinder(
            point,
            range,
            RANGE_HALF_HEIGHT,
            -RANGE_HALF_HEIGHT,
        )
    }
}

/// Whether the player, as the sense knows them, looks at `point` within
/// `angle` degrees (strictly below): the difference of the player's yaw and
/// the yaw from the player to the point. The original also takes the range,
/// which it does not read.
///
/// # Panics
///
/// As [`yaw_between_points`] and [`signed_angle_difference`].
#[doc(alias = "func_8080110C_subaddiedialog")]
pub fn player_faces<W: ActorWorld + PlayerWorld + PartyWorld>(
    world: &mut W,
    point: &Vec3,
    angle: i32,
) -> bool {
    let player_position = world.framework().player_sense.position();
    let towards_point = yaw_between_points(&player_position, point);
    let slot = world.main_player();
    let yaw = world.yaw_of(slot);
    abs_f32(signed_angle_difference(yaw, towards_point)) < angle as f32
}

/// Whether an actor at `point` with the yaw `yaw` looks at the player, as
/// the sense knows them, within `angle` degrees (strictly below). The
/// original also takes the range, which it does not read.
///
/// # Panics
///
/// As [`yaw_between_points`] and [`signed_angle_difference`].
#[doc(alias = "func_8080118C_subaddiedialog")]
pub fn faces_player(framework: &Framework, point: &Vec3, yaw: i32, angle: i32) -> bool {
    let player_position = framework.player_sense.position();
    let towards_player = yaw_between_points(point, &player_position);
    abs_f32(signed_angle_difference(yaw as f32, towards_player)) < angle as f32
}

/// Takes the talk button's press away from the player. The original
/// returns 0, which its callers return in turn (here: they return their
/// own false).
#[doc(alias = "func_8080141C_subaddiedialog")]
pub fn cancel_talk<W: PlayerWorld + PartyWorld>(world: &mut W) {
    let slot = world.main_player();
    world.cancel_talk(slot);
}

/// Whether the main player can be talked to: asks the player's own test
/// (any form, the given classes).
fn player_can_talk<W: PlayerWorld + PartyWorld>(world: &mut W, classes: TalkClasses) -> bool {
    let slot = world.main_player();
    world.can_talk(slot, ANY_TRANSFORMATION, classes.0)
}

/// Whether the talk button is down for the first frame, and the player's
/// word for a talk on the button: the word as it is, 0 for no.
fn talk_on_button<W: PlayerWorld + PartyWorld + EngineWorld>(
    world: &mut W,
    classes: TalkClasses,
) -> i32 {
    if world.input().hold_frames(TALK_PAD, Button::B) != BUTTON_JUST_PRESSED {
        return 0;
    }
    let slot = world.main_player();
    i32::from(world.can_talk_on_button(slot, ANY_TRANSFORMATION, classes.0))
}

/// Fires once when the player can talk to the actor; re-arms (the latch is
/// rewritten with the range test's answer) after the player has left the
/// range. The latch is the actor's [`BehaviourFlags::talk_latched`](crate::actors::framework::flags::BehaviourFlags::talk_latched).
#[doc(alias = "subaddiedialog_entrypoint_0")]
pub fn talk_once_per_visit<W: ActorWorld + PlayerWorld + PartyWorld>(
    world: &mut W,
    actor: ActorIndex,
    range: i32,
    classes: TalkClasses,
) -> bool {
    let this = world.actors().get(actor);
    let position = this.position;
    if this.behaviour.talk_latched() {
        let within = player_in_talk_range(world.framework(), &position, range, classes);
        world
            .actors_mut()
            .get_mut(actor)
            .behaviour
            .set_talk_latched(within);
        return false;
    }
    if can_talk(world, &position, range, classes) {
        world
            .actors_mut()
            .get_mut(actor)
            .behaviour
            .set_talk_latched(true);
        return true;
    }
    false
}

/// In range and the player able to talk.
#[doc(alias = "subaddiedialog_entrypoint_1")]
pub fn can_talk<W: ActorWorld + PlayerWorld + PartyWorld>(
    world: &mut W,
    point: &Vec3,
    range: i32,
    classes: TalkClasses,
) -> bool {
    player_in_talk_range(world.framework(), point, range, classes)
        && player_can_talk(world, classes)
}

/// In range, the player able to talk and facing the actor; a player who does
/// not face it has their talk press taken away ([`cancel_talk`]).
#[doc(alias = "subaddiedialog_entrypoint_2")]
pub fn can_talk_facing<W: ActorWorld + PlayerWorld + PartyWorld>(
    world: &mut W,
    point: &Vec3,
    range: i32,
    angle: i32,
    classes: TalkClasses,
) -> bool {
    if !can_talk(world, point, range, classes) {
        return false;
    }
    if !player_faces(world, point, angle) {
        cancel_talk(world);
        return false;
    }
    true
}

/// As [`can_talk_facing`], and the actor (with the yaw `yaw`) must face the
/// player too.
#[doc(alias = "subaddiedialog_entrypoint_3")]
pub fn can_talk_face_to_face<W: ActorWorld + PlayerWorld + PartyWorld>(
    world: &mut W,
    point: &Vec3,
    yaw: i32,
    range: i32,
    angle: i32,
    classes: TalkClasses,
) -> bool {
    if !can_talk(world, point, range, classes) {
        return false;
    }
    if !player_faces(world, point, angle) || !faces_player(world.framework(), point, yaw, angle) {
        cancel_talk(world);
        return false;
    }
    true
}

/// The player's word for a talk on the button, when the actor is in range
/// (with a point; without one the range is not tested) and the button has
/// just been pressed; 0 otherwise.
#[doc(alias = "subaddiedialog_entrypoint_4")]
pub fn talk_button<W>(world: &mut W, point: Option<&Vec3>, range: i32, classes: TalkClasses) -> i32
where
    W: ActorWorld + PlayerWorld + PartyWorld + EngineWorld,
{
    if let Some(point) = point
        && !player_in_talk_range(world.framework(), point, range, classes)
    {
        return 0;
    }
    talk_on_button(world, classes)
}

/// As [`talk_button`] with a point, and the player must face it.
#[doc(alias = "subaddiedialog_entrypoint_5")]
pub fn talk_button_facing<W>(
    world: &mut W,
    point: &Vec3,
    range: i32,
    angle: i32,
    classes: TalkClasses,
) -> i32
where
    W: ActorWorld + PlayerWorld + PartyWorld + EngineWorld,
{
    if !player_in_talk_range(world.framework(), point, range, classes) {
        return 0;
    }
    if !player_faces(world, point, angle) {
        return 0;
    }
    talk_on_button(world, classes)
}

/// As [`talk_button_facing`], and the actor (with the yaw `yaw`) must face
/// the player too.
#[doc(alias = "subaddiedialog_entrypoint_6")]
pub fn talk_button_face_to_face<W>(
    world: &mut W,
    point: &Vec3,
    yaw: i32,
    range: i32,
    angle: i32,
    classes: TalkClasses,
) -> i32
where
    W: ActorWorld + PlayerWorld + PartyWorld + EngineWorld,
{
    if !player_in_talk_range(world.framework(), point, range, classes) {
        return 0;
    }
    if !player_faces(world, point, angle) || !faces_player(world.framework(), point, yaw, angle) {
        return 0;
    }
    talk_on_button(world, classes)
}

/// As [`talk_button`] with a point, for an approach: the range test is a
/// sphere with [`ApproachOptions::SPHERE_RANGE`] (the sphere bit is added
/// to the classes of the range test only; the player gets the classes as
/// they are).
#[doc(alias = "func_80801208_subaddiedialog")]
pub fn talk_button_in_range<W>(
    world: &mut W,
    point: &Vec3,
    range: i32,
    classes: TalkClasses,
    options: ApproachOptions,
) -> i32
where
    W: ActorWorld + PlayerWorld + PartyWorld + EngineWorld,
{
    if !player_in_talk_range(
        world.framework(),
        point,
        range,
        range_classes(classes, options),
    ) {
        return 0;
    }
    talk_on_button(world, classes)
}

/// Whether a dialog may start right now: no cutscene runs, the main player
/// is in play and nothing keeps them from interacting, and no dialog runs.
/// Each is asked only when the one before allowed.
#[doc(alias = "subaddiedialog_entrypoint_16")]
pub fn dialog_may_start<W>(world: &mut W) -> bool
where
    W: PlayerWorld + PartyWorld + CutsceneWorld + DialogWorld,
{
    if world.in_cutscene() {
        return false;
    }
    let player = world.main_player();
    if player.is_none() || !world.is_present(player) {
        return false;
    }
    if !world.can_interact(player) {
        return false;
    }
    !world.dialog_active()
}

// ---- the approach dialogs ----

/// Everything an approach dialog reaches.
pub trait ApproachWorld:
    ActorWorld + PlayerWorld + PartyWorld + EngineWorld + DialogWorld + ProgressWorld + AnimationWorld
{
}

impl<W> ApproachWorld for W where
    W: ActorWorld
        + PlayerWorld
        + PartyWorld
        + EngineWorld
        + DialogWorld
        + ProgressWorld
        + AnimationWorld
{
}

/// The classes of a walk-up's range test: the sphere bit is added for
/// [`ApproachOptions::SPHERE_RANGE`].
fn range_classes(classes: TalkClasses, options: ApproachOptions) -> TalkClasses {
    if options.has(ApproachOptions::SPHERE_RANGE) {
        TalkClasses(classes.0 | TalkClasses::FIRST.0)
    } else {
        classes
    }
}

/// The classes the rules name, as the player's talk test gets them.
fn rules_classes(rules: &ApproachRules) -> TalkClasses {
    TalkClasses(u32::from(rules.classes))
}

/// What one case of an approach decided.
enum Attempt {
    /// The case does not apply; the next one is tried.
    NotThisCase,
    /// The approach ends with this answer (a dialog id, or none).
    Done(Option<u32>),
}

/// The facing tests the rules ask for: the player must face the actor
/// ([`ApproachOptions::PLAYER_MUST_FACE`]), then the actor the player
/// ([`ApproachOptions::ACTOR_MUST_FACE`], with the actor's yaw as an integer).
fn facing_tests_pass<W: ApproachWorld>(
    world: &mut W,
    actor: ActorIndex,
    point: &Vec3,
    rules: &ApproachRules,
) -> bool {
    let angle = i32::from(rules.facing_angle);
    if rules.options.has(ApproachOptions::PLAYER_MUST_FACE) && !player_faces(world, point, angle) {
        return false;
    }
    if rules.options.has(ApproachOptions::ACTOR_MUST_FACE) {
        let yaw = truncate_to_i32(world.actors().get(actor).rotation.y);
        if !faces_player(world.framework(), point, yaw, angle) {
            return false;
        }
    }
    true
}

/// The range test of a walk-up (with the sphere bit for
/// [`ApproachOptions::SPHERE_RANGE`]), then the facing tests.
fn in_talk_position<W: ApproachWorld>(
    world: &mut W,
    actor: ActorIndex,
    point: &Vec3,
    rules: &ApproachRules,
) -> bool {
    let classes = range_classes(rules_classes(rules), rules.options);
    player_in_talk_range(world.framework(), point, i32::from(rules.range), classes)
        && facing_tests_pass(world, actor, point, rules)
}

/// Starts the actor's animation of the rules, if they name one.
fn start_talk_animation<W: ApproachWorld>(world: &mut W, actor: ActorIndex, rules: &ApproachRules) {
    if rules.animation != 0 {
        play_animation(world, actor, AnimationIndex(u32::from(rules.animation)));
    }
}

/// The dialog options of a start: the rules' with `added` unless `plain`.
fn dialog_options(rules: &ApproachRules, added: u32, plain: ApproachOptions) -> u32 {
    let options = u32::from(rules.dialog_options);
    if rules.options.has(plain) {
        options
    } else {
        options | added
    }
}

/// Starts the actor's dialog at `point`; whether the dialog system took it.
fn start_actor_dialog<W: ApproachWorld>(
    world: &mut W,
    actor: ActorIndex,
    point: &Vec3,
    rules: &ApproachRules,
    dialog: u32,
    options: u32,
) -> bool {
    let owner = world.actors().get(actor).marker;
    let argument = rules.dialog_argument;
    start_dialog(world, owner, dialog, options, Some(point), argument) != 0
}

/// The data-driven approach dialog: tries up to three cases in a fixed order
/// and ends at the first that applies (the plan's §6). Answers the dialog
/// started, `None` for none. In order:
///
/// 1. **Other form** (the dialog names forms, has an other-form dialog, and
///    the player is not in those forms): a walk-up with the other-form flag
///    (the flag is set and not yet raised), else the button.
/// 2. **First** (the first dialog has not been held): the player must be in
///    the forms; a walk-up.
/// 3. **Repeat** (the button): the player must be in the forms.
///
/// A failed test on a walk-up path ends with none and no cancel; a failed
/// test on a button path, and a start that the dialog system refuses on
/// either path, takes the talk press away ([`cancel_talk`]).
///
/// # Panics
///
/// As the facing tests and the progress flag (`game_flag`).
#[doc(alias = "subaddiedialog_entrypoint_7")]
pub fn approach<W: ApproachWorld>(
    world: &mut W,
    actor: ActorIndex,
    point: &Vec3,
    dialog: &ApproachDialog,
) -> Option<u32> {
    if let Attempt::Done(answer) = other_form_case(world, actor, point, dialog) {
        return answer;
    }
    if let Attempt::Done(answer) = first_case(world, actor, point, dialog) {
        return answer;
    }
    repeat_case(world, actor, point, dialog)
}

/// The other-form case of [`approach`].
fn other_form_case<W: ApproachWorld>(
    world: &mut W,
    actor: ActorIndex,
    point: &Vec3,
    dialog: &ApproachDialog,
) -> Attempt {
    let rules = &dialog.rules;
    if TransformationMask(dialog.transformations) == ANY_TRANSFORMATION
        || dialog.other_form_dialog == 0
    {
        return Attempt::NotThisCase;
    }
    let player = world.main_player();
    if world.has_transformation_in(player, TransformationMask(dialog.transformations)) {
        return Attempt::NotThisCase;
    }
    let held = i32::from(rules.other_form_flag);
    if held != 0 && !world.progress_flag(game_flag(held)) {
        // The walk-up: the dialog was not held yet.
        if !in_talk_position(world, actor, point, rules) {
            return Attempt::Done(None);
        }
        if !rules.options.has(ApproachOptions::SKIP_PLAYER_TEST)
            && !player_can_talk(world, rules_classes(rules))
        {
            return Attempt::Done(None);
        }
        let options = dialog_options(rules, DIALOG_OPTIONS_FIRST, ApproachOptions::PLAIN_FIRST);
        let id = u32::from(dialog.other_form_dialog);
        if start_actor_dialog(world, actor, point, rules, id, options) {
            world.set_progress_flag(game_flag(held));
            start_talk_animation(world, actor, rules);
            return Attempt::Done(Some(id));
        }
    } else if talk_button_in_range(
        world,
        point,
        i32::from(rules.range),
        rules_classes(rules),
        rules.options,
    ) != 0
    {
        // The button: the dialog was held (or has no flag).
        if !facing_tests_pass(world, actor, point, rules) {
            cancel_talk(world);
            return Attempt::Done(None);
        }
        let options = dialog_options(rules, DIALOG_OPTIONS_REPEAT, ApproachOptions::PLAIN_REPEAT);
        let id = u32::from(dialog.other_form_dialog);
        if start_actor_dialog(world, actor, point, rules, id, options) {
            start_talk_animation(world, actor, rules);
            return Attempt::Done(Some(id));
        }
    }
    cancel_talk(world);
    Attempt::Done(None)
}

/// The first case of [`approach`]: a walk-up while the first dialog has not
/// been held.
fn first_case<W: ApproachWorld>(
    world: &mut W,
    actor: ActorIndex,
    point: &Vec3,
    dialog: &ApproachDialog,
) -> Attempt {
    let rules = &dialog.rules;
    if !first_dialog_pending(world, actor, rules.options, i32::from(rules.first_flag)) {
        return Attempt::NotThisCase;
    }
    let player = world.main_player();
    if !world.has_transformation_in(player, TransformationMask(dialog.transformations)) {
        return Attempt::Done(None);
    }
    if !in_talk_position(world, actor, point, rules) {
        return Attempt::Done(None);
    }
    if !rules.options.has(ApproachOptions::SKIP_PLAYER_TEST)
        && !player_can_talk(world, rules_classes(rules))
    {
        return Attempt::Done(None);
    }
    let options = dialog_options(rules, DIALOG_OPTIONS_FIRST, ApproachOptions::PLAIN_FIRST);
    let id = u32::from(dialog.first_dialog);
    if start_actor_dialog(world, actor, point, rules, id, options) {
        mark_first_dialog_held(world, actor, rules.options, u32::from(rules.first_flag));
        start_talk_animation(world, actor, rules);
        return Attempt::Done(Some(id));
    }
    cancel_talk(world);
    Attempt::Done(None)
}

/// The repeat case of [`approach`], the last: the button. Without it the
/// approach ends with none and no cancel.
fn repeat_case<W: ApproachWorld>(
    world: &mut W,
    actor: ActorIndex,
    point: &Vec3,
    dialog: &ApproachDialog,
) -> Option<u32> {
    let rules = &dialog.rules;
    if talk_button_in_range(
        world,
        point,
        i32::from(rules.range),
        rules_classes(rules),
        rules.options,
    ) == 0
    {
        return None;
    }
    let player = world.main_player();
    if !world.has_transformation_in(player, TransformationMask(dialog.transformations)) {
        cancel_talk(world);
        return None;
    }
    if !facing_tests_pass(world, actor, point, rules) {
        cancel_talk(world);
        return None;
    }
    let options = dialog_options(rules, DIALOG_OPTIONS_REPEAT, ApproachOptions::PLAIN_REPEAT);
    let id = u32::from(dialog.repeat_dialog);
    if start_actor_dialog(world, actor, point, rules, id, options) {
        start_talk_animation(world, actor, rules);
        return Some(id);
    }
    cancel_talk(world);
    None
}

/// The approach dialog with a table of texts by transformation: the same
/// procedure as [`approach`] over the rules and the rows' texts for the
/// player's form, in the order first, repeat, other form. A text of a role
/// that no row of the player's form holds takes its case away; the main
/// player's slot is asked once and kept. Negative dialogs are resolved by
/// the actor ([`resolve_dialog`]) just before they start.
///
/// Without the button (the repeat case with a text of its role) the approach
/// ends with none and no cancel; in the other-form case, as in [`approach`],
/// a failed button test cancels.
///
/// # Panics
///
/// As [`approach`].
#[doc(alias = "subaddiedialog_entrypoint_8")]
pub fn approach_by_form<W: ApproachWorld>(
    world: &mut W,
    actor: ActorIndex,
    point: &Vec3,
    rules: &ApproachRules,
    texts: &[FormDialog],
) -> Option<u32> {
    let player = world.main_player();
    let (mut first, mut repeat, mut other_form) = (0i32, 0i32, 0i32);
    // One pass finds the first text of each role for the player's form;
    // the player is asked per row and role while that role is unfound.
    for row in texts {
        let dialog = i32::from(row.dialog);
        if first == 0
            && world.has_transformation_in(player, TransformationMask(row.transformations))
            && row.role == DialogRole::FIRST
        {
            first = dialog;
        }
        if repeat == 0
            && world.has_transformation_in(player, TransformationMask(row.transformations))
            && row.role == DialogRole::REPEAT
        {
            repeat = dialog;
        }
        if other_form == 0
            && world.has_transformation_in(player, TransformationMask(row.transformations))
            && row.role == DialogRole::OTHER_FORM
        {
            other_form = dialog;
        }
    }
    if first != 0
        && let Attempt::Done(answer) = first_text_case(world, actor, point, rules, player, first)
    {
        return answer;
    }
    if repeat != 0 {
        return repeat_text_case(world, actor, point, rules, repeat);
    }
    if other_form != 0 {
        return other_form_text_case(world, actor, point, rules, player, other_form);
    }
    None
}

/// The first case of [`approach_by_form`]: a walk-up while the first dialog
/// has not been held.
fn first_text_case<W: ApproachWorld>(
    world: &mut W,
    actor: ActorIndex,
    point: &Vec3,
    rules: &ApproachRules,
    player: PlayerSlot,
    first: i32,
) -> Attempt {
    if !first_dialog_pending(world, actor, rules.options, i32::from(rules.first_flag)) {
        return Attempt::NotThisCase;
    }
    if !in_talk_position(world, actor, point, rules) {
        return Attempt::Done(None);
    }
    if !rules.options.has(ApproachOptions::SKIP_PLAYER_TEST)
        && !world.can_talk(player, ANY_TRANSFORMATION, rules_classes(rules).0)
    {
        return Attempt::Done(None);
    }
    let options = dialog_options(rules, DIALOG_OPTIONS_FIRST, ApproachOptions::PLAIN_FIRST);
    let id = resolve_dialog(world, actor, first, DialogRole::FIRST);
    if start_actor_dialog(world, actor, point, rules, id as u32, options) {
        mark_first_dialog_held(world, actor, rules.options, u32::from(rules.first_flag));
        start_talk_animation(world, actor, rules);
        return Attempt::Done(Some(id as u32));
    }
    cancel_talk(world);
    Attempt::Done(None)
}

/// The repeat case of [`approach_by_form`], taken when the player's form has
/// a text of the role: the button, else none.
fn repeat_text_case<W: ApproachWorld>(
    world: &mut W,
    actor: ActorIndex,
    point: &Vec3,
    rules: &ApproachRules,
    repeat: i32,
) -> Option<u32> {
    if talk_button_in_range(
        world,
        point,
        i32::from(rules.range),
        rules_classes(rules),
        rules.options,
    ) == 0
    {
        return None;
    }
    if !facing_tests_pass(world, actor, point, rules) {
        cancel_talk(world);
        return None;
    }
    let options = dialog_options(rules, DIALOG_OPTIONS_REPEAT, ApproachOptions::PLAIN_REPEAT);
    let id = resolve_dialog(world, actor, repeat, DialogRole::REPEAT);
    if start_actor_dialog(world, actor, point, rules, id as u32, options) {
        start_talk_animation(world, actor, rules);
        return Some(id as u32);
    }
    cancel_talk(world);
    None
}

/// The other-form case of [`approach_by_form`], taken when the player's form
/// has a text of the role (and neither of the cases before ended it): a
/// walk-up while the other-form flag is not raised, else the button.
fn other_form_text_case<W: ApproachWorld>(
    world: &mut W,
    actor: ActorIndex,
    point: &Vec3,
    rules: &ApproachRules,
    player: PlayerSlot,
    other_form: i32,
) -> Option<u32> {
    let held = i32::from(rules.other_form_flag);
    if held != 0 && !world.progress_flag(game_flag(held)) {
        if !in_talk_position(world, actor, point, rules) {
            return None;
        }
        if !rules.options.has(ApproachOptions::SKIP_PLAYER_TEST)
            && !world.can_talk(player, ANY_TRANSFORMATION, rules_classes(rules).0)
        {
            return None;
        }
        let options = dialog_options(rules, DIALOG_OPTIONS_FIRST, ApproachOptions::PLAIN_FIRST);
        let id = resolve_dialog(world, actor, other_form, DialogRole::OTHER_FORM);
        if start_actor_dialog(world, actor, point, rules, id as u32, options) {
            world.set_progress_flag(game_flag(held));
            start_talk_animation(world, actor, rules);
            return Some(id as u32);
        }
    } else if talk_button_in_range(
        world,
        point,
        i32::from(rules.range),
        rules_classes(rules),
        rules.options,
    ) != 0
    {
        if !facing_tests_pass(world, actor, point, rules) {
            cancel_talk(world);
            return None;
        }
        let options = dialog_options(rules, DIALOG_OPTIONS_REPEAT, ApproachOptions::PLAIN_REPEAT);
        let id = resolve_dialog(world, actor, other_form, DialogRole::OTHER_FORM);
        if start_actor_dialog(world, actor, point, rules, id as u32, options) {
            start_talk_animation(world, actor, rules);
            return Some(id as u32);
        }
    }
    cancel_talk(world);
    None
}

/// The role of the first row for the player's form whose resolved dialog is
/// `dialog` ([`DialogRole::NONE`] for none). The player is asked per row,
/// and the row's dialog is resolved only for a row of the player's form.
#[doc(alias = "subaddiedialog_entrypoint_9")]
pub fn role_of_dialog<W: ActorWorld + PlayerWorld + PartyWorld>(
    world: &mut W,
    actor: ActorIndex,
    dialog: i32,
    texts: &[FormDialog],
) -> DialogRole {
    let player = world.main_player();
    for row in texts {
        if world.has_transformation_in(player, TransformationMask(row.transformations))
            && resolve_dialog(world, actor, i32::from(row.dialog), row.role) == dialog
        {
            return row.role;
        }
    }
    DialogRole::NONE
}

/// The argument of the message that asks an actor to resolve a negative
/// dialog: the role in the high half, the low 16 bits of the dialog's
/// negation in the low half.
fn resolve_argument(dialog: i32, role: DialogRole) -> i32 {
    (i32::from(role.0) << 16) | (dialog.wrapping_neg() & 0xFFFF)
}

/// Resolves a dialog: a negative one is asked of the actor (message
/// [`Message::RESOLVE_DIALOG`], whose reply is the dialog), any other is
/// itself.
#[doc(alias = "func_808010C8_subaddiedialog")]
pub fn resolve_dialog<W: ActorWorld>(
    world: &mut W,
    actor: ActorIndex,
    dialog: i32,
    role: DialogRole,
) -> i32 {
    if dialog < 0 {
        send_message(
            world,
            actor,
            Message::RESOLVE_DIALOG,
            resolve_argument(dialog, role),
        )
    } else {
        dialog
    }
}

/// Whether the first dialog has not been held yet: the actor's latch is
/// clear with [`ApproachOptions::ONCE_PER_ACTOR`], else the flag is a flag
/// (not 0) and its progress flag is not raised yet. A flag of 0 is no flag
/// and gives false.
///
/// # Panics
///
/// If the flag is used and does not fit a halfword (`game_flag`).
#[doc(alias = "func_80801394_subaddiedialog")]
pub fn first_dialog_pending<W: ActorWorld + ProgressWorld>(
    world: &mut W,
    actor: ActorIndex,
    options: ApproachOptions,
    flag: i32,
) -> bool {
    if options.has(ApproachOptions::ONCE_PER_ACTOR) {
        return !world.actors().get(actor).behaviour.talk_latched();
    }
    flag != 0 && !world.progress_flag(game_flag(flag))
}

/// Marks the first dialog as held: the actor's latch with
/// [`ApproachOptions::ONCE_PER_ACTOR`], else the progress flag.
///
/// # Panics
///
/// If the flag is used and does not fit a halfword (`game_flag`).
#[doc(alias = "func_808013E4_subaddiedialog")]
pub fn mark_first_dialog_held<W: ActorWorld + ProgressWorld>(
    world: &mut W,
    actor: ActorIndex,
    options: ApproachOptions,
    flag: u32,
) {
    if options.has(ApproachOptions::ONCE_PER_ACTOR) {
        world
            .actors_mut()
            .get_mut(actor)
            .behaviour
            .set_talk_latched(true);
        return;
    }
    world.set_progress_flag(game_flag(flag));
}

// ---- starting and answering ----

/// Starts a dialog with the camera looking at `camera_target`, or where it
/// looks without one; the dialog system's answer as it is (0: refused). The
/// dialog gets no hooks.
#[doc(alias = "subaddiedialog_entrypoint_11")]
pub fn start_dialog<W: DialogWorld>(
    world: &mut W,
    owner: Option<MarkerId>,
    dialog: u32,
    options: u32,
    camera_target: Option<&Vec3>,
    argument: i16,
) -> u32 {
    world.start_dialog(
        DialogId(dialog),
        options,
        camera_target,
        owner,
        DialogHooks::default(),
        argument,
    )
}

/// The argument of a dialog message: two values' low halves, the first in
/// the high half (the original builds two `s16` in memory and reads them as
/// one big-endian word).
fn pack_halves(first: i32, second: i32) -> i32 {
    (i32::from(first as i16) << 16) | i32::from(second as u16)
}

/// Sends one of the dialog's messages to an actor, with two halfwords as its
/// argument; the actor's reply. The messages are [`Message::DIALOG_ENDED`]
/// (entry point 12), [`Message::DIALOG_STEP`] (13), [`Message::DIALOG_CHOICE`]
/// (14) and [`Message::DIALOG_QUERY`] (15).
#[doc(alias = "subaddiedialog_entrypoint_12")]
#[doc(alias = "subaddiedialog_entrypoint_13")]
#[doc(alias = "subaddiedialog_entrypoint_14")]
#[doc(alias = "subaddiedialog_entrypoint_15")]
pub fn send_dialog_message<W: ActorWorld>(
    world: &mut W,
    target: MarkerId,
    message: Message,
    first: i32,
    second: i32,
) -> i32 {
    send_to_marker(world, target, message, pack_halves(first, second))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_options_are_bit_tests() {
        let options = ApproachOptions(0x46);
        assert!(options.has(ApproachOptions::PLAYER_MUST_FACE));
        assert!(options.has(ApproachOptions::ACTOR_MUST_FACE));
        assert!(options.has(ApproachOptions::ONCE_PER_ACTOR));
        assert!(!options.has(ApproachOptions::SKIP_PLAYER_TEST));
        assert!(!options.has(ApproachOptions::PLAIN_REPEAT));
        assert!(!options.has(ApproachOptions::PLAIN_FIRST));
        assert!(!options.has(ApproachOptions::SPHERE_RANGE));
        assert!(ApproachOptions(0x80).has(ApproachOptions(0xC0)));
    }

    #[test]
    fn the_sphere_bit_is_added_to_the_range_classes_only_on_request() {
        assert_eq!(
            range_classes(TalkClasses(8), ApproachOptions::SPHERE_RANGE),
            TalkClasses(9)
        );
        assert_eq!(
            range_classes(TalkClasses(8), ApproachOptions(0x5F)),
            TalkClasses(8)
        );
    }

    #[test]
    fn a_plain_dialog_gets_no_options_added() {
        let rules = ApproachRules {
            dialog_options: 0x10,
            options: ApproachOptions::PLAIN_FIRST,
            ..ApproachRules::default()
        };
        assert_eq!(
            dialog_options(&rules, DIALOG_OPTIONS_FIRST, ApproachOptions::PLAIN_FIRST),
            0x10
        );
        assert_eq!(
            dialog_options(&rules, DIALOG_OPTIONS_REPEAT, ApproachOptions::PLAIN_REPEAT),
            0x13
        );
    }

    #[test]
    fn only_a_role_of_the_players_own_form_counts() {
        assert!(!DialogRole::is_for_own_form(0));
        assert!(DialogRole::is_for_own_form(1));
        assert!(DialogRole::is_for_own_form(2));
        assert!(!DialogRole::is_for_own_form(3));
        assert!(DialogRole::is_for_own_form(4));
        assert!(DialogRole::is_for_own_form(-1));
        assert!(DialogRole::is_for_own_form(0x300));
    }

    #[test]
    fn a_resolve_request_holds_the_role_and_the_low_half_of_the_negation() {
        assert_eq!(resolve_argument(-1, DialogRole::FIRST), 0x0001_0001);
        assert_eq!(
            resolve_argument(-0x1234, DialogRole::OTHER_FORM),
            0x0003_1234
        );
        // The negation wraps: -0x8000 is 0x8000, whose low half is 0x8000.
        assert_eq!(resolve_argument(-0x8000, DialogRole::REPEAT), 0x0002_8000);
        // Only the low 16 bits of the negation count.
        assert_eq!(resolve_argument(-0x1_0005, DialogRole::REPEAT), 0x0002_0005);
        assert_eq!(resolve_argument(i32::MIN, DialogRole::FIRST), 0x0001_0000);
    }

    #[test]
    fn the_two_halves_of_a_dialog_message_are_packed_high_first() {
        assert_eq!(pack_halves(1, 2), 0x0001_0002);
        assert_eq!(pack_halves(-1, 0), 0xFFFF_0000u32 as i32);
        assert_eq!(pack_halves(0, -1), 0x0000_FFFF);
        // Values above 0xFFFF keep their low halves.
        assert_eq!(pack_halves(0x1_2345, 0x6_789A), 0x2345_789A);
        assert_eq!(pack_halves(0x8000, 0x8000), 0x8000_8000u32 as i32);
    }

    #[test]
    fn a_progress_flag_must_be_a_halfword() {
        assert_eq!(game_flag(0), GameFlag(0));
        assert_eq!(game_flag(0xFFFF), GameFlag(0xFFFF));
        assert_eq!(game_flag(0xFFFF_u32), GameFlag(0xFFFF));
    }

    #[test]
    #[should_panic(expected = "progress flag outside")]
    fn a_progress_flag_beyond_a_halfword_panics() {
        let _ = game_flag(0x1_0000);
    }

    #[test]
    #[should_panic(expected = "progress flag outside")]
    fn a_negative_progress_flag_panics() {
        let _ = game_flag(-1);
    }
}
