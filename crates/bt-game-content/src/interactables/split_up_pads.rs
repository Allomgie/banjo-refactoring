//! The Split Up pads of Isle o' Hags, one podium for Banjo and one for Kazooie (TU
//! `ch/podiumbankaz.c`, overlay `chpodiumbankaz`, 11 functions). Once the Split Up ability is
//! learned the pads light up; stepping on one starts the split-up interrupt, and the pad waits
//! until its player is back (the interrupt that sends the player back is accepted). The first
//! visit shows a dialog.
//!
//! | Original | Rust |
//! |---|---|
//! | `chpodiumbankaz_entrypoint_0` | [`banjo_info`] |
//! | `chpodiumbankaz_entrypoint_1` | [`kazooie_info`] |
//! | `func_80800000_chpodiumbankaz` | [`first_update`] |
//! | `func_80800044_chpodiumbankaz` | [`first_visit_text`] |
//! | `func_808000B8_chpodiumbankaz`, `func_80800170_chpodiumbankaz` | [`update`] (with [`banjo_update`], [`kazooie_update`]) |
//! | `func_80800228_chpodiumbankaz` | [`banjo_stepped_on`] |
//! | `func_80800318_chpodiumbankaz` | [`kazooie_stepped_on`] |
//! | `func_808003C4_chpodiumbankaz` | [`on_ability_learned`] |
//! | `func_808003EC_chpodiumbankaz`, `func_80800464_chpodiumbankaz` | [`on_message`] (with [`banjo_on_message`], [`kazooie_on_message`]) |
//!
//! # Equivalence decisions
//!
//! - **\[D\] Two updates, two message hooks.** The two pads' updates differ only in the interrupt
//!   that sends the player back, and their message hooks only in the flag and the step: one
//!   function of each takes the pad's [`SplitUpSide`], and the two hooks of a pad are thin.
//!   The steps differ (two forms, the deflection, the yaw) and stay two functions.
//! - **\[D\] The stepping pad.** The original's step takes the actor's marker and looks the actor
//!   up again; the port passes the actor.
//! - **The standard slots.** The descriptor's other slots hold the framework's functions
//!   (`func_80105834`, `func_80101870`, `func_80108ED0`, `func_80107C2C`); the kind sets only its
//!   own hooks, as the other kinds of the content do.

use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindEntry};
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::ActorId;
use bt_game_core::actors::framework::kit::talk::TalkClasses;
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::world::ActorWorld;
use bt_game_core::actors::player::{
    AbilityId, InterruptId, InterruptReply, PlayerSlot, TransformationId,
};
use bt_game_core::subsystems::physics::deflect::KeepOutMask;
use bt_game_core::subsystems::progress::GameFlag;

/// The overlay `chpodiumbankaz`'s place in the overlay table.
const OVERLAY: u16 = 545;
/// Where the descriptors lie: `D_80800500_chpodiumbankaz` (Banjo's) and
/// `D_80800548_chpodiumbankaz` (Kazooie's).
const BANJO_DESCRIPTOR: u32 = 0x8080_0500;
const KAZOOIE_DESCRIPTOR: u32 = 0x8080_0548;
/// The actor ids the kinds are registered under.
const BANJO_PAD: ActorId = ActorId(0x157);
const KAZOOIE_PAD: ActorId = ActorId(0x156);

/// The Split Up ability.
const SPLIT_UP: AbilityId = AbilityId(0x1C);
/// The alphas of the pad before and after the ability is learned.
const DIM_ALPHA: u32 = 0x87;
const LIT_ALPHA: u32 = 0xFF;
/// The flag of the first visit's dialog, the dialog, its options and the range it is shown in.
const FIRST_VISIT_SEEN: GameFlag = GameFlag(0x4F4);
const FIRST_VISIT_DIALOG: u32 = 0xD82;
const FIRST_VISIT_OPTIONS: u32 = 0xE;
const FIRST_VISIT_RANGE: i32 = 250;
/// The pad's states (its animations): waiting, stepped on, and waiting for the player's return.
const WAITING: u32 = 1;
const STEPPED_ON: u32 = 2;
const PLAYER_AWAY: u32 = 3;
/// The interrupts that send the player to split up.
const BANJO_SPLIT: InterruptId = InterruptId(0x3A);
const KAZOOIE_SPLIT: InterruptId = InterruptId(0x3B);
/// The keep-out cylinder that pushes Banjo off the pad: its top, bottom and radius, and the mask.
const KEEP_OUT_TOP: f32 = 125.0;
const KEEP_OUT_BOTTOM: f32 = 0.0;
const KEEP_OUT_RADIUS: f32 = 40.0;
const KEEP_OUT_MASK: KeepOutMask = KeepOutMask(0x1C);
/// What the message hooks answer.
const HANDLED: i32 = 1;
const UNKNOWN: i32 = 0;

/// What a pad differs by: the interrupt that sends its player back, and the flag that lets the
/// pad act.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SplitUpSide {
    /// The interrupt that asks the player to come back.
    pub return_interrupt: InterruptId,
    /// The flag that is set once the player may use the pad.
    pub enabled: GameFlag,
}

/// Banjo's pad.
pub const BANJO: SplitUpSide = SplitUpSide {
    return_interrupt: InterruptId(4),
    enabled: GameFlag(0xA84),
};

/// Kazooie's pad.
pub const KAZOOIE: SplitUpSide = SplitUpSide {
    return_interrupt: InterruptId(5),
    enabled: GameFlag(0xAC2),
};

/// What the Split Up pads ask of the world besides the actors, one method per original callee
/// that leaves the content. Each takes the signature of the port item it stands for.
pub trait SplitUpPadsServices {
    /// `func_800DA298` (`Progress::get`): whether a game flag is set.
    fn flag_is_set(&mut self, flag: GameFlag) -> bool;
    /// `func_800DA544` (`Progress::set`): sets a game flag.
    fn set_flag(&mut self, flag: GameFlag);
    /// `func_800C6E38` (`Progress::ability_learned`): whether an ability is learned.
    fn ability_learned(&mut self, ability: AbilityId) -> bool;
    /// `_subaddiedialog_entrypoint_1` (`can_talk`): whether the player can talk at a point.
    fn can_talk(&mut self, point: &Vec3, range: i32, classes: TalkClasses) -> bool;
    /// `_subaddiedialog_entrypoint_11` (`start_dialog`): starts a dialog spoken by a marker.
    fn start_dialog(
        &mut self,
        owner: Option<MarkerId>,
        dialog: u32,
        options: u32,
        camera_target: &Vec3,
        argument: i16,
    ) -> u32;
    /// `func_80101FDC` (`start_animation`): starts an animation of the actor.
    fn start_animation(&mut self, actor: ActorIndex, index: AnimationIndex);
    /// `func_800F6BE4` (`Players::in_use`): whether the slot holds a player.
    fn player_in_use(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F5410` (`Player::transformation`): what a player is.
    fn transformation_of(&mut self, player: PlayerSlot) -> TransformationId;
    /// `func_800F5A00` (`Player::position`): a player's position.
    fn player_position(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_800F7B9C` (`send_interrupt`): sends a player an interrupt.
    fn send_interrupt(&mut self, player: PlayerSlot, interrupt: InterruptId) -> InterruptReply;
    /// `func_800F7CF4` (`send_interrupt_at`): sends a player an interrupt with a position.
    fn send_interrupt_at(
        &mut self,
        player: PlayerSlot,
        interrupt: InterruptId,
        position: &Vec3,
    ) -> InterruptReply;
    /// `func_800F7D38` (`send_interrupt_at_with_value`): sends a player an interrupt with a
    /// position and a value.
    fn send_interrupt_at_with_value(
        &mut self,
        player: PlayerSlot,
        interrupt: InterruptId,
        position: &Vec3,
        value: f32,
    ) -> InterruptReply;
    /// `_sudeflect_entrypoint_1` (`keep_out_of_cylinder`): pushes what the mask selects out of a
    /// cylinder.
    fn keep_out_of_cylinder(
        &mut self,
        centre: &Vec3,
        y_max: f32,
        y_min: f32,
        radius: f32,
        mask: KeepOutMask,
    ) -> KeepOutMask;
}

/// What the Split Up pads' functions need of the world.
pub trait SplitUpPadsBounds: ActorWorld + SplitUpPadsServices {}

impl<W> SplitUpPadsBounds for W where W: ActorWorld + SplitUpPadsServices {}

/// The descriptor of Banjo's pad (`chpodiumbankaz_entrypoint_0`).
#[doc(alias = "chpodiumbankaz_entrypoint_0")]
pub fn banjo_info<W: SplitUpPadsBounds>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(banjo_update::<W>),
        first_update: Some(first_update::<W>),
        on_message: Some(banjo_on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The descriptor of Kazooie's pad (`chpodiumbankaz_entrypoint_1`).
#[doc(alias = "chpodiumbankaz_entrypoint_1")]
pub fn kazooie_info<W: SplitUpPadsBounds>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(kazooie_update::<W>),
        first_update: Some(first_update::<W>),
        on_message: Some(kazooie_on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The kinds of the module with the actor id each is registered under.
pub fn split_up_pads_kinds<W: SplitUpPadsBounds>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![
        (
            BANJO_PAD,
            KindEntry {
                data: kind_data(OVERLAY, BANJO_DESCRIPTOR),
                info: banjo_info::<W>,
            },
        ),
        (
            KAZOOIE_PAD,
            KindEntry {
                data: kind_data(OVERLAY, KAZOOIE_DESCRIPTOR),
                info: kazooie_info::<W>,
            },
        ),
    ]
}

/// The actor's marker.
///
/// # Panics
///
/// If the actor has none.
fn marker_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> MarkerId {
    world
        .actors()
        .get(actor)
        .marker
        .expect("split-up pad: the actor has no marker")
}

/// The player the pad waits for: the presentation's kind index.
fn player_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> PlayerSlot {
    PlayerSlot(world.actors().get(actor).presentation.kind_index() as i32)
}

/// The first update: the pad is lit once the Split Up ability is learned, dim before.
#[doc(alias = "func_80800000_chpodiumbankaz")]
pub fn first_update<W: SplitUpPadsBounds>(world: &mut W, actor: ActorIndex) {
    let alpha = if world.ability_learned(SPLIT_UP) {
        LIT_ALPHA
    } else {
        DIM_ALPHA
    };
    world
        .actors_mut()
        .get_mut(actor)
        .set_alpha_and_stop_fade(alpha);
}

/// The first visit: a player near the pad that has not seen the dialog is shown it, and the flag
/// remembers it.
#[doc(alias = "func_80800044_chpodiumbankaz")]
pub fn first_visit_text<W: SplitUpPadsBounds>(world: &mut W, actor: ActorIndex) {
    if world.flag_is_set(FIRST_VISIT_SEEN) {
        return;
    }
    let position = world.actors().get(actor).position;
    if world.can_talk(&position, FIRST_VISIT_RANGE, TalkClasses(0)) {
        let marker = marker_of(world, actor);
        let shown = world.start_dialog(
            Some(marker),
            FIRST_VISIT_DIALOG,
            FIRST_VISIT_OPTIONS,
            &position,
            0,
        );
        if shown != 0 {
            world.set_flag(FIRST_VISIT_SEEN);
        }
    }
}

/// A frame of a pad: waiting shows the first visit's dialog, a step on it waits for the player,
/// and a player that is gone or accepts the interrupt back lets the pad wait again.
#[doc(alias = "func_808000B8_chpodiumbankaz")]
#[doc(alias = "func_80800170_chpodiumbankaz")]
pub fn update<W: SplitUpPadsBounds>(world: &mut W, actor: ActorIndex, side: &SplitUpSide) {
    match world.actors().get(actor).territory.kind_state() {
        WAITING => first_visit_text(world, actor),
        STEPPED_ON => world.start_animation(actor, AnimationIndex(PLAYER_AWAY)),
        PLAYER_AWAY => {
            let player = player_of(world, actor);
            if !world.player_in_use(player)
                || world.send_interrupt(player, side.return_interrupt) == InterruptReply::ACCEPTED
            {
                world.start_animation(actor, AnimationIndex(WAITING));
            }
        }
        _ => {}
    }
}

/// Banjo's pad's update.
pub fn banjo_update<W: SplitUpPadsBounds>(world: &mut W, actor: ActorIndex) {
    update(world, actor, &BANJO);
}

/// Kazooie's pad's update.
pub fn kazooie_update<W: SplitUpPadsBounds>(world: &mut W, actor: ActorIndex) {
    update(world, actor, &KAZOOIE);
}

/// Banjo-Kazooie or Banjo steps on Banjo's pad: with the ability learned, the pad sends the
/// player the split-up interrupt (or already waits for it) and takes the player; Banjo alone is
/// kept out of the pad's cylinder.
#[doc(alias = "func_80800228_chpodiumbankaz")]
pub fn banjo_stepped_on<W: SplitUpPadsBounds>(
    world: &mut W,
    actor: ActorIndex,
    player: PlayerSlot,
) {
    if !world.ability_learned(SPLIT_UP) {
        return;
    }
    let form = world.transformation_of(player);
    if form != TransformationId::BANJO_KAZOOIE && form != TransformationId::BANJO {
        return;
    }
    let this = world.actors().get(actor);
    let (state, position, yaw) = (this.territory.kind_state(), this.position, this.rotation.y);
    if state == PLAYER_AWAY
        || world.send_interrupt_at_with_value(player, BANJO_SPLIT, &position, yaw)
            == InterruptReply::ACCEPTED
    {
        if form == TransformationId::BANJO {
            let at = world.player_position(player);
            world.keep_out_of_cylinder(
                &at,
                KEEP_OUT_TOP,
                KEEP_OUT_BOTTOM,
                KEEP_OUT_RADIUS,
                KEEP_OUT_MASK,
            );
        }
        take_player(world, actor, player);
    }
}

/// Kazooie steps on Kazooie's pad: with the ability learned, the pad sends the player the
/// split-up interrupt (or already waits for it) and takes the player.
#[doc(alias = "func_80800318_chpodiumbankaz")]
pub fn kazooie_stepped_on<W: SplitUpPadsBounds>(
    world: &mut W,
    actor: ActorIndex,
    player: PlayerSlot,
) {
    if !world.ability_learned(SPLIT_UP) {
        return;
    }
    let form = world.transformation_of(player);
    if form != TransformationId::KAZOOIE {
        return;
    }
    let this = world.actors().get(actor);
    let (state, position) = (this.territory.kind_state(), this.position);
    if state == PLAYER_AWAY
        || world.send_interrupt_at(player, KAZOOIE_SPLIT, &position) == InterruptReply::ACCEPTED
    {
        take_player(world, actor, player);
    }
}

/// The pad remembers its player and is stepped on.
fn take_player<W: SplitUpPadsBounds>(world: &mut W, actor: ActorIndex, player: PlayerSlot) {
    world
        .actors_mut()
        .get_mut(actor)
        .presentation
        .set_kind_index(player.0 as u32);
    world.start_animation(actor, AnimationIndex(STEPPED_ON));
}

/// A player learns an ability: the pad is lit when it is the Split Up ability.
#[doc(alias = "func_808003C4_chpodiumbankaz")]
pub fn on_ability_learned<W: SplitUpPadsBounds>(
    world: &mut W,
    actor: ActorIndex,
    ability: AbilityId,
) {
    if ability == SPLIT_UP {
        world
            .actors_mut()
            .get_mut(actor)
            .set_alpha_and_stop_fade(LIT_ALPHA);
    }
}

/// The messages of a pad: an ability learned, and a player that stands on the pad (which acts
/// when the pad's flag is set, by `stepped_on`).
#[doc(alias = "func_808003EC_chpodiumbankaz")]
#[doc(alias = "func_80800464_chpodiumbankaz")]
pub fn on_message<W: SplitUpPadsBounds>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
    side: &SplitUpSide,
    stepped_on: fn(&mut W, ActorIndex, PlayerSlot),
) -> i32 {
    match message {
        Message::ABILITY_LEARNED => {
            on_ability_learned(world, actor, AbilityId(argument));
            HANDLED
        }
        Message::STOOD_ON_TALK => {
            if world.flag_is_set(side.enabled) {
                stepped_on(world, actor, PlayerSlot(argument));
            }
            HANDLED
        }
        _ => UNKNOWN,
    }
}

/// Banjo's pad's messages.
pub fn banjo_on_message<W: SplitUpPadsBounds>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    on_message(
        world,
        actor,
        message,
        argument,
        &BANJO,
        banjo_stepped_on::<W>,
    )
}

/// Kazooie's pad's messages.
pub fn kazooie_on_message<W: SplitUpPadsBounds>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    on_message(
        world,
        actor,
        message,
        argument,
        &KAZOOIE,
        kazooie_stepped_on::<W>,
    )
}
