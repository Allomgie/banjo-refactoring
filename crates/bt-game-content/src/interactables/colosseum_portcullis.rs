//! The Colosseum facade's portcullis and its switches (TUs `ch/lava/archgrill.c`, overlay
//! `chlavaarchgrill`, 5 functions; `ch/lava/archgrill3switches.c`, overlay
//! `chlavaarchgrill3switches`, 11 functions; `ch/lava/archgrillswitch.c`, overlay
//! `chlavaarchgrillswitch`, 3 functions): the portcullises of Hailfire Peaks' lava side that rise
//! in stages. The decompilation says "arch grill".
//!
//! - The **portcullis** (0x288; three placements, variants 0x32 to 0x34) is a state machine of its
//!   own over a table of rules ([`PortcullisRule`], ROM content). A message that matches a rule
//!   moves it to the rule's next state, may start a camera shot, and does the rule's action
//!   ([`PortcullisAction`]): it sets a delay, advances the stage counter (three bits of progress
//!   flags from 0xA1A) and tells every portcullis how far the others have risen. The update waits
//!   or slides, in the eleven states of [`states`].
//! - The three **switches** (0x492, 0x493, 0x494) are [`LinkedSwitch`] members that tell the
//!   portcullises when they go down and up. They are named by place: [`SwitchParams`].
//! - The **inert switch** (0x287) is a switch of the library whose own hooks do nothing.
//!
//! | Original | Rust |
//! |---|---|
//! | `chlavaarchgrill_entrypoint_0` | [`portcullis_info`] |
//! | `func_80800000_chlavaarchgrill` | [`portcullis_first_update`] |
//! | `func_80800044_chlavaarchgrill` | [`portcullis_on_message`] with [`apply_rule_action`] |
//! | `func_80800288_chlavaarchgrill` | [`start_slide_after_delay`] |
//! | `func_808002D0_chlavaarchgrill` | [`portcullis_update`] with [`step_slide`] |
//! | `chlavaarchgrill3switches_entrypoint_0` to `_2` | [`far_switch_info`], [`top_switch_info`], [`middle_switch_info`] |
//! | `func_80800000_chlavaarchgrill3switches` (bind) | [`bind_linked`] in the three first updates |
//! | `func_80800020_chlavaarchgrill3switches` (tell the portcullises) | [`on_message_linked`] in the three message hooks |
//! | `func_808000C0`, `func_80800124`, `func_80800188` | the first updates of the three switches |
//! | `func_808000F0`, `func_80800154`, `func_808001B8` | their message hooks |
//! | `chlavaarchgrillswitch_entrypoint_0` | [`inert_switch_info`] |
//! | `func_80800014_chlavaarchgrillswitch`, `func_80800000_chlavaarchgrillswitch` | [`inert_switch_first_update`], [`inert_switch_on_message`] |
//!
//! # Equivalence decisions
//!
//! - **\[D\] The rules are ROM content** (`D_80800610_chlavaarchgrill`, 12 rows of 10 bytes): the
//!   search takes the first row whose variant, message, state, argument and stage all match; a row
//!   that matches variant and message but not the rest does not end it. The message is compared as
//!   16 bits and the argument as 8.
//! - **\[D\] The switches' helpers** (bind the flag and the pressers; send the press or the
//!   release, then the library; the three first updates declare a result and pass their caller's
//!   two arguments on undeclared) are the library's linked switch with the constants below.
//! - **A message reaches every portcullis.** The two actions that tell the others send to every
//!   actor of the kind, this one too (the send calls this hook again).
//! - **The slides** of the four sliding states differ in their timer's range, the heights in
//!   halves of the portcullis' travel and the sound at the end ([`PortcullisSlide`]); the travel
//!   is 190 units at the actor's scale. A state that waits starts the slide when its delay is
//!   over (state 10 waits on the delay itself and starts the long slide).

use crate::interactables::door::DoorWorld;
use crate::interactables::door::run::kind_state;
use crate::interactables::kind_data;
use crate::interactables::switch::{
    self, LinkedSwitch, Switch, SwitchWorld, bind_linked, on_message_linked,
};
use crate::kind::{ActorInfo, KindEntry, KindState, local, local_mut};
use bt_core::math::scalar::remap_cosine_eased;
use bt_game_core::actors::framework::animation::playback::{AnimationIndex, start_animation};
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::kit::audio::{SoundDesc, play_one_shot, update_loop_sound};
use bt_game_core::actors::framework::markers::set_draw_layer;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::{ActorIndex, ActorWorld};
use bt_game_core::actors::player::TransformationMask;
use bt_game_core::subsystems::camera::pod::PodFlags;
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::scene::DrawLayer;

/// The overlays' places in the overlay table: `chlavaarchgrill`, `chlavaarchgrill3switches` and
/// `chlavaarchgrillswitch`.
const PORTCULLIS_OVERLAY: u16 = 497;
const SWITCHES_OVERLAY: u16 = 517;
const INERT_OVERLAY: u16 = 490;

/// The actor ids of the kinds.
pub const PORTCULLIS: ActorId = ActorId(0x288);
pub const FAR_SWITCH: ActorId = ActorId(0x492);
pub const TOP_SWITCH: ActorId = ActorId(0x493);
pub const MIDDLE_SWITCH: ActorId = ActorId(0x494);
pub const INERT_SWITCH: ActorId = ActorId(0x287);

/// What the module's kinds need of the world together.
pub trait ColosseumPortcullisWorld: DoorWorld + SwitchWorld {}

impl<W: DoorWorld + SwitchWorld> ColosseumPortcullisWorld for W {}

/// The first of the three flags of the switches (far, top and middle): flag 0xA1D plus the
/// switch's index.
pub const PORTCULLIS_SWITCH_FLAGS: GameFlag = GameFlag(0xA1D);

/// The first of the three progress flags that hold the stage counter.
const STAGE_FLAGS: GameFlag = GameFlag(0xA1A);

/// The stage counter's width in bits.
const STAGE_BITS: i32 = 3;

/// The seconds a portcullis waits before it rises again after an action that sets the delay
/// (the delay is stored as 0.75 s).
const ACTION_DELAY: f32 = 0.75;

/// The layer the portcullis is drawn in.
const DRAW_LAYER: DrawLayer = DrawLayer(2);

/// The height of the portcullis' travel in units of its scale.
const TRAVEL_PER_SCALE: f32 = 190.0;

/// The seconds of a slide to half height, and of the long slide to the top.
const SLIDE_SECONDS: f32 = 2.0;
const LONG_SLIDE_SECONDS: f32 = 4.0;

/// The pod's flags of a shot that is shown alone and of one that ends the current shot first.
const SHOT_FLAGS: PodFlags = PodFlags(0x10);
const REPLACING_SHOT_FLAGS: PodFlags = PodFlags(0x2010);

/// The messages between the portcullises and their switches: each switch's press and release, in
/// the order of the rules' table.
pub mod messages {
    use bt_game_core::actors::framework::Message;

    /// The middle switch went down.
    pub const MIDDLE_PRESSED: Message = Message(0x5D);
    /// The middle switch came up.
    pub const MIDDLE_RELEASED: Message = Message(0x5E);
    /// The top switch went down.
    pub const TOP_PRESSED: Message = Message(0x61);
    /// The top switch came up.
    pub const TOP_RELEASED: Message = Message(0x62);
    /// The far switch went down.
    pub const FAR_PRESSED: Message = Message(0x63);
    /// The far switch came up.
    pub const FAR_RELEASED: Message = Message(0x64);
    /// What a portcullis tells all portcullises when the first half has risen: the number of the
    /// top switch's press.
    pub const HALF_RISEN: Message = TOP_PRESSED;
    /// What a portcullis tells all portcullises when the whole has risen: the number of the middle
    /// switch's press.
    pub const FULL_RISEN: Message = MIDDLE_PRESSED;
}

/// The portcullis' states (the actor's state number, which the rules name).
pub mod states {
    use bt_game_core::actors::framework::animation::playback::AnimationIndex;

    /// Down.
    pub const LOWERED: AnimationIndex = AnimationIndex(1);
    /// Waits for the first half's slide.
    pub const WAITING_FIRST_HALF: AnimationIndex = AnimationIndex(2);
    /// Rises to half height.
    pub const RISING_FIRST_HALF: AnimationIndex = AnimationIndex(3);
    /// Half up.
    pub const HALF_UP: AnimationIndex = AnimationIndex(4);
    /// Waits for the second half's slide.
    pub const WAITING_SECOND_HALF: AnimationIndex = AnimationIndex(5);
    /// Rises from half height to the top, with the stop sound.
    pub const RISING_SECOND_HALF: AnimationIndex = AnimationIndex(6);
    /// Up.
    pub const UP: AnimationIndex = AnimationIndex(7);
    /// Waits to drop.
    pub const WAITING_TO_DROP: AnimationIndex = AnimationIndex(8);
    /// Drops to the bottom, with the stop sound, and ends lowered.
    pub const DROPPING: AnimationIndex = AnimationIndex(9);
    /// Waits on its own delay and starts the long rise.
    pub const WAITING_FULL_RISE: AnimationIndex = AnimationIndex(10);
    /// Rises from the bottom to the top and ends up for good.
    pub const RISING_FULLY: AnimationIndex = AnimationIndex(11);
    /// Stays up.
    pub const UP_FOR_GOOD: AnimationIndex = AnimationIndex(12);
}

/// What a rule's match does besides the new state and the shot (the rule's byte 8).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PortcullisAction(pub u8);

impl PortcullisAction {
    /// Sets the delay.
    pub const DELAY: PortcullisAction = PortcullisAction(1);
    /// Stores stage 1 and tells every portcullis that the first half has risen.
    pub const STAGE_1_AND_TELL_HALF: PortcullisAction = PortcullisAction(2);
    /// Sets the delay and stores stage 2.
    pub const DELAY_AND_STAGE_2: PortcullisAction = PortcullisAction(3);
    /// Stores stage 3 and tells every portcullis that the whole has risen.
    pub const STAGE_3_AND_TELL_FULL: PortcullisAction = PortcullisAction(4);
    /// Sets the delay and stores stage 4.
    pub const DELAY_AND_STAGE_4: PortcullisAction = PortcullisAction(5);
}

/// One row of the portcullis' rules (10 bytes of `D_80800610_chlavaarchgrill`): when the portcullis
/// of a variant gets a message in a state, with an argument, at a stage, what it does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PortcullisRule {
    /// +0. The placement value of the portcullis.
    pub variant: u8,
    /// +2. The message, compared as 16 bits.
    pub message: u16,
    /// +4. The message's argument.
    pub argument: u8,
    /// +5. The state the portcullis has to be in.
    pub state: u8,
    /// +6. The state it moves to.
    pub next_state: u8,
    /// +7. The camera node of the shot that starts; 0 for none.
    pub shot: u8,
    /// +8. What it does besides.
    pub action: PortcullisAction,
    /// +9. The stage counter's value the rule needs.
    pub stage: u8,
}

/// The portcullis' ROM content (`Content::interactables.colosseum_portcullis`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PortcullisData {
    /// `D_80800610_chlavaarchgrill`: the rules, in the table's order (the first match wins).
    pub rules: Vec<PortcullisRule>,
    /// `D_80800688_chlavaarchgrill`: the loop sound of a slide.
    pub slide_sound: SoundDesc,
    /// `D_80800698_chlavaarchgrill`: the sound at the end of a slide.
    pub stop_sound: SoundDesc,
}

/// The portcullis' local words 0 and 5.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Portcullis {
    /// Word 0 (+0x18). The seconds the portcullis waits.
    pub delay: f32,
    /// Word 5 (+0x2C). The height of the lowered portcullis (the height it was placed at).
    pub lowered_height: f32,
}

impl KindState for Portcullis {}

/// How a sliding state moves the portcullis: its timer counts down through the range, the height
/// goes between two levels (fractions of the travel above the lowered height), and the end of the
/// slide starts the next state, with the stop sound or without.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PortcullisSlide {
    /// The timer's values at the input range's two ends.
    pub timer_range: [f32; 2],
    /// The levels at the output range's two ends.
    pub levels: [f32; 2],
    /// The state after the slide.
    pub next: AnimationIndex,
    /// Whether the stop sound plays at the end.
    pub stop_sound: bool,
}

/// State 3: the first half up.
pub const FIRST_HALF_SLIDE: PortcullisSlide = PortcullisSlide {
    timer_range: [0.0, SLIDE_SECONDS],
    levels: [0.5, 0.0],
    next: states::HALF_UP,
    stop_sound: false,
};

/// State 6: the second half up.
pub const SECOND_HALF_SLIDE: PortcullisSlide = PortcullisSlide {
    timer_range: [0.0, SLIDE_SECONDS],
    levels: [1.0, 0.5],
    next: states::UP,
    stop_sound: true,
};

/// State 9: the drop to the bottom.
pub const DROP_SLIDE: PortcullisSlide = PortcullisSlide {
    timer_range: [SLIDE_SECONDS, 0.0],
    levels: [0.5, 0.0],
    next: states::LOWERED,
    stop_sound: true,
};

/// State 11: the long rise to the top.
pub const FULL_SLIDE: PortcullisSlide = PortcullisSlide {
    timer_range: [0.0, LONG_SLIDE_SECONDS],
    levels: [1.0, 0.0],
    next: states::UP_FOR_GOOD,
    stop_sound: false,
};

/// What a switch binds and sends: its flag, the transformations that press it, and the portcullises'
/// messages for its going down and up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SwitchParams {
    /// The flag, as an offset from [`PORTCULLIS_SWITCH_FLAGS`].
    pub flag_index: u16,
    /// The transformations that press the switch.
    pub pressers: TransformationMask,
    /// The message when it goes down.
    pub pressed: Message,
    /// The message when it comes up.
    pub released: Message,
}

impl SwitchParams {
    /// The linked switch these parameters make: it tells every portcullis.
    pub const fn link(self) -> LinkedSwitch {
        LinkedSwitch {
            flag: GameFlag(PORTCULLIS_SWITCH_FLAGS.0 + self.flag_index),
            pressers: Some(self.pressers),
            deactivates_when_pressed: false,
            target: PORTCULLIS,
            on_pressed: self.pressed,
            on_released: Some(self.released),
            shot: None,
            library_on_press: true,
        }
    }
}

/// The far switch (`D_808001F0_chlavaarchgrill3switches`), away from the facade; it holds the top
/// half open.
pub const FAR: SwitchParams = SwitchParams {
    flag_index: 0,
    pressers: TransformationMask(0x200),
    pressed: messages::FAR_PRESSED,
    released: messages::FAR_RELEASED,
};

/// The top switch (`D_80800238_chlavaarchgrill3switches`), beside the top portcullis.
pub const TOP: SwitchParams = SwitchParams {
    flag_index: 1,
    pressers: TransformationMask(0x400),
    pressed: messages::TOP_PRESSED,
    released: messages::TOP_RELEASED,
};

/// The middle switch (`D_80800280_chlavaarchgrill3switches`), beside the middle portcullis.
pub const MIDDLE: SwitchParams = SwitchParams {
    flag_index: 2,
    pressers: TransformationMask(0x200),
    pressed: messages::MIDDLE_PRESSED,
    released: messages::MIDDLE_RELEASED,
};

const FAR_LINK: LinkedSwitch = FAR.link();
const TOP_LINK: LinkedSwitch = TOP.link();
const MIDDLE_LINK: LinkedSwitch = MIDDLE.link();

/// The kinds of the module with the actor id each is registered under.
pub fn colosseum_portcullis_kinds<W: ColosseumPortcullisWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![
        (
            PORTCULLIS,
            KindEntry {
                data: kind_data(PORTCULLIS_OVERLAY, 0x8080_06A4),
                info: portcullis_info::<W>,
            },
        ),
        (
            FAR_SWITCH,
            KindEntry {
                data: kind_data(SWITCHES_OVERLAY, 0x8080_01F0),
                info: far_switch_info::<W>,
            },
        ),
        (
            TOP_SWITCH,
            KindEntry {
                data: kind_data(SWITCHES_OVERLAY, 0x8080_0238),
                info: top_switch_info::<W>,
            },
        ),
        (
            MIDDLE_SWITCH,
            KindEntry {
                data: kind_data(SWITCHES_OVERLAY, 0x8080_0280),
                info: middle_switch_info::<W>,
            },
        ),
        (
            INERT_SWITCH,
            KindEntry {
                data: kind_data(INERT_OVERLAY, 0x8080_0030),
                info: inert_switch_info::<W>,
            },
        ),
    ]
}

/// The descriptor of the portcullis (`chlavaarchgrill_entrypoint_0`).
#[doc(alias = "chlavaarchgrill_entrypoint_0")]
pub fn portcullis_info<W: ColosseumPortcullisWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(portcullis_update::<W> as ActorHook<W>),
        first_update: Some(portcullis_first_update::<W> as ActorHook<W>),
        on_message: Some(portcullis_on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The descriptor of the far switch (`chlavaarchgrill3switches_entrypoint_0`).
#[doc(alias = "chlavaarchgrill3switches_entrypoint_0")]
pub fn far_switch_info<W: SwitchWorld>() -> ActorInfo<W> {
    portcullis_switch_info(far_switch_first_update::<W>, far_switch_on_message::<W>)
}

/// The descriptor of the top switch (`chlavaarchgrill3switches_entrypoint_1`).
#[doc(alias = "chlavaarchgrill3switches_entrypoint_1")]
pub fn top_switch_info<W: SwitchWorld>() -> ActorInfo<W> {
    portcullis_switch_info(top_switch_first_update::<W>, top_switch_on_message::<W>)
}

/// The descriptor of the middle switch (`chlavaarchgrill3switches_entrypoint_2`).
#[doc(alias = "chlavaarchgrill3switches_entrypoint_2")]
pub fn middle_switch_info<W: SwitchWorld>() -> ActorInfo<W> {
    portcullis_switch_info(
        middle_switch_first_update::<W>,
        middle_switch_on_message::<W>,
    )
}

/// The descriptor of one of the three switches: the library's update and the two hooks of the
/// switch.
fn portcullis_switch_info<W: SwitchWorld>(
    first_update: fn(&mut W, ActorIndex),
    on_message: fn(&mut W, ActorIndex, Message, i32) -> i32,
) -> ActorInfo<W> {
    ActorInfo {
        update: Some(switch::update::<W, Switch> as ActorHook<W>),
        first_update: Some(first_update),
        on_message: Some(on_message as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The descriptor of the inert switch (`chlavaarchgrillswitch_entrypoint_0`): the library's update
/// for a switch that the flag releases, and hooks that do nothing.
#[doc(alias = "chlavaarchgrillswitch_entrypoint_0")]
pub fn inert_switch_info<W: SwitchWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(switch::update_released_by_flag::<W, Switch> as ActorHook<W>),
        first_update: Some(inert_switch_first_update::<W> as ActorHook<W>),
        on_message: Some(inert_switch_on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The portcullis' first update (`func_80800000_chlavaarchgrill`): remembers the height it was
/// placed at, resets the stage counter and moves to its draw layer.
#[doc(alias = "func_80800000_chlavaarchgrill")]
pub fn portcullis_first_update<W: DoorWorld>(world: &mut W, actor: ActorIndex) {
    let height = world.actors().get(actor).position.y;
    local_mut::<W, Portcullis>(world, actor).lowered_height = height;
    world.set_progress_counter(STAGE_FLAGS, 0, STAGE_BITS);
    set_draw_layer(world.framework_mut(), actor, DRAW_LAYER);
}

/// The portcullis' message hook (`func_80800044_chlavaarchgrill`): the first rule whose variant,
/// message, state, argument and stage all match moves the portcullis to its next state, starts
/// the rule's shot if it has one, and does its action. The reply is 1, or 4 for a shot that
/// replaced another; 0 when no rule matches.
#[doc(alias = "func_80800044_chlavaarchgrill")]
pub fn portcullis_on_message<W: ColosseumPortcullisWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    let stage = world.progress_counter(STAGE_FLAGS, STAGE_BITS);
    let variant = world.actors().get(actor).behaviour.placement_value();
    let state = kind_state(world, actor).0;
    let Some(rule) = world
        .content()
        .interactables
        .colosseum_portcullis
        .rules
        .iter()
        .copied()
        .find(|rule| {
            u32::from(rule.variant) == variant
                && message.0 == i32::from(rule.message)
                && u32::from(rule.state) == state
                && argument == i32::from(rule.argument)
                && stage == i32::from(rule.stage)
        })
    else {
        return 0;
    };
    start_animation(world, actor, AnimationIndex(u32::from(rule.next_state)));
    let mut reply = 1;
    if rule.shot != 0 {
        let marker = world.actors().get(actor).marker;
        if rule.argument != 0 {
            world.main_release_pod(false);
            world.main_enter_pod_with_node_camera(
                marker,
                None,
                i32::from(rule.shot),
                REPLACING_SHOT_FLAGS,
            );
            reply = 4;
        } else {
            world.main_enter_pod_with_node_camera(marker, None, i32::from(rule.shot), SHOT_FLAGS);
        }
    }
    apply_rule_action(world, actor, rule.action);
    reply
}

/// What a rule does besides the move (the `switch` of `func_80800044_chlavaarchgrill`): sets the
/// delay, stores a stage, tells every portcullis; an action the table does not use does nothing.
pub fn apply_rule_action<W: ColosseumPortcullisWorld>(
    world: &mut W,
    actor: ActorIndex,
    action: PortcullisAction,
) {
    match action {
        PortcullisAction::DELAY => local_mut::<W, Portcullis>(world, actor).delay = ACTION_DELAY,
        PortcullisAction::STAGE_1_AND_TELL_HALF => {
            world.set_progress_counter(STAGE_FLAGS, 1, STAGE_BITS);
            world.send_to_actor_id(PORTCULLIS, messages::HALF_RISEN, 0);
        }
        PortcullisAction::DELAY_AND_STAGE_2 => {
            local_mut::<W, Portcullis>(world, actor).delay = ACTION_DELAY;
            world.set_progress_counter(STAGE_FLAGS, 2, STAGE_BITS);
        }
        PortcullisAction::STAGE_3_AND_TELL_FULL => {
            world.set_progress_counter(STAGE_FLAGS, 3, STAGE_BITS);
            world.send_to_actor_id(PORTCULLIS, messages::FULL_RISEN, 0);
        }
        PortcullisAction::DELAY_AND_STAGE_4 => {
            local_mut::<W, Portcullis>(world, actor).delay = ACTION_DELAY;
            world.set_progress_counter(STAGE_FLAGS, 4, STAGE_BITS);
        }
        _ => {}
    }
}

/// Counts the delay down; when it is over the portcullis moves to the state of its slide and
/// starts the slide's timer (`func_80800288_chlavaarchgrill`).
#[doc(alias = "func_80800288_chlavaarchgrill")]
pub fn start_slide_after_delay<W: DoorWorld>(
    world: &mut W,
    actor: ActorIndex,
    next: AnimationIndex,
) {
    if step_delay(world, actor) {
        start_animation(world, actor, next);
        world.actors_mut().get_mut(actor).timer = SLIDE_SECONDS;
    }
}

/// Counts the portcullis' delay down by the frame's time; whether it ran out.
fn step_delay<W: DoorWorld>(world: &mut W, actor: ActorIndex) -> bool {
    let mut delay = local::<W, Portcullis>(world, actor).delay;
    let over = world.frame_time().step_timer(&mut delay);
    local_mut::<W, Portcullis>(world, actor).delay = delay;
    over
}

/// The portcullis' update (`func_808002D0_chlavaarchgrill`): in the waiting states the delay
/// counts down and starts the next slide; in the four sliding states it moves; state 10 waits on
/// its delay and starts the long slide; the others do nothing.
#[doc(alias = "func_808002D0_chlavaarchgrill")]
pub fn portcullis_update<W: DoorWorld>(world: &mut W, actor: ActorIndex) {
    match kind_state(world, actor) {
        states::WAITING_FIRST_HALF => {
            start_slide_after_delay(world, actor, states::RISING_FIRST_HALF)
        }
        states::RISING_FIRST_HALF => step_slide(world, actor, &FIRST_HALF_SLIDE),
        states::WAITING_SECOND_HALF => {
            start_slide_after_delay(world, actor, states::RISING_SECOND_HALF)
        }
        states::RISING_SECOND_HALF => step_slide(world, actor, &SECOND_HALF_SLIDE),
        states::WAITING_TO_DROP => start_slide_after_delay(world, actor, states::DROPPING),
        states::DROPPING => step_slide(world, actor, &DROP_SLIDE),
        states::WAITING_FULL_RISE => {
            if step_delay(world, actor) {
                start_animation(world, actor, states::RISING_FULLY);
                world.actors_mut().get_mut(actor).timer = LONG_SLIDE_SECONDS;
            }
        }
        states::RISING_FULLY => step_slide(world, actor, &FULL_SLIDE),
        _ => {}
    }
}

/// One frame of a slide: the timer counts down, the height follows it between the slide's two
/// levels, the loop sound goes on, and at the end the portcullis moves to the next state (with the
/// stop sound for the slides that have one).
pub fn step_slide<W: DoorWorld>(world: &mut W, actor: ActorIndex, slide: &PortcullisSlide) {
    let mut timer = world.actors().get(actor).timer;
    let done = world.frame_time().step_timer(&mut timer);
    let scale = world.actors().get(actor).scale;
    let lowered = local::<W, Portcullis>(world, actor).lowered_height;
    let travel = TRAVEL_PER_SCALE * scale;
    let [timer_start, timer_end] = slide.timer_range;
    let [level_start, level_end] = slide.levels;
    let height = remap_cosine_eased(
        timer,
        timer_start,
        timer_end,
        travel * level_start + lowered,
        travel * level_end + lowered,
    );
    let this = world.actors_mut().get_mut(actor);
    this.timer = timer;
    this.position.y = height;
    let position = this.position;
    let data = &world.content().interactables.colosseum_portcullis;
    let (slide_sound, stop_sound) = (data.slide_sound, data.stop_sound);
    update_loop_sound(world, actor, &position, true, slide_sound);
    if done {
        start_animation(world, actor, slide.next);
        if slide.stop_sound {
            play_one_shot(world, actor, Some(&position), stop_sound);
        }
    }
}

/// The far switch's first update (`func_808000C0_chlavaarchgrill3switches`): binds its flag and
/// its pressers.
#[doc(alias = "func_808000C0_chlavaarchgrill3switches")]
#[doc(alias = "func_80800000_chlavaarchgrill3switches")]
pub fn far_switch_first_update<W: SwitchWorld>(world: &mut W, actor: ActorIndex) {
    bind_linked::<W, Switch>(world, actor, &FAR_LINK);
}

/// The far switch's message hook (`func_808000F0_chlavaarchgrill3switches`): the portcullises
/// are told when it goes down or up; the reply is the library's.
#[doc(alias = "func_808000F0_chlavaarchgrill3switches")]
#[doc(alias = "func_80800020_chlavaarchgrill3switches")]
pub fn far_switch_on_message<W: SwitchWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    on_message_linked::<W, Switch>(world, actor, message, argument, &FAR_LINK)
}

/// The top switch's first update (`func_80800124_chlavaarchgrill3switches`).
#[doc(alias = "func_80800124_chlavaarchgrill3switches")]
pub fn top_switch_first_update<W: SwitchWorld>(world: &mut W, actor: ActorIndex) {
    bind_linked::<W, Switch>(world, actor, &TOP_LINK);
}

/// The top switch's message hook (`func_80800154_chlavaarchgrill3switches`).
#[doc(alias = "func_80800154_chlavaarchgrill3switches")]
pub fn top_switch_on_message<W: SwitchWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    on_message_linked::<W, Switch>(world, actor, message, argument, &TOP_LINK)
}

/// The middle switch's first update (`func_80800188_chlavaarchgrill3switches`).
#[doc(alias = "func_80800188_chlavaarchgrill3switches")]
pub fn middle_switch_first_update<W: SwitchWorld>(world: &mut W, actor: ActorIndex) {
    bind_linked::<W, Switch>(world, actor, &MIDDLE_LINK);
}

/// The middle switch's message hook (`func_808001B8_chlavaarchgrill3switches`).
#[doc(alias = "func_808001B8_chlavaarchgrill3switches")]
pub fn middle_switch_on_message<W: SwitchWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    on_message_linked::<W, Switch>(world, actor, message, argument, &MIDDLE_LINK)
}

/// The inert switch's first update (`func_80800014_chlavaarchgrillswitch`): empty.
#[doc(alias = "func_80800014_chlavaarchgrillswitch")]
pub fn inert_switch_first_update<W: ActorWorld>(_world: &mut W, _actor: ActorIndex) {}

/// The inert switch's message hook (`func_80800000_chlavaarchgrillswitch`): answers 0 to every
/// message.
#[doc(alias = "func_80800000_chlavaarchgrillswitch")]
pub fn inert_switch_on_message<W: ActorWorld>(
    _world: &mut W,
    _actor: ActorIndex,
    _message: Message,
    _argument: i32,
) -> i32 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_switches_have_the_originals_flags_and_messages() {
        let (far, top, middle) = (FAR.link(), TOP.link(), MIDDLE.link());
        assert_eq!(
            (far.flag, top.flag, middle.flag),
            (GameFlag(0xA1D), GameFlag(0xA1E), GameFlag(0xA1F))
        );
        assert_eq!(far.pressers, Some(TransformationMask(0x200)));
        assert_eq!(top.pressers, Some(TransformationMask(0x400)));
        assert_eq!(middle.pressers, Some(TransformationMask(0x200)));
        assert_eq!(
            (far.on_pressed, far.on_released),
            (Message(0x63), Some(Message(0x64)))
        );
        assert_eq!(
            (top.on_pressed, top.on_released),
            (Message(0x61), Some(Message(0x62)))
        );
        assert_eq!(
            (middle.on_pressed, middle.on_released),
            (Message(0x5D), Some(Message(0x5E)))
        );
        assert!(far.target == PORTCULLIS && top.target == PORTCULLIS);
    }

    #[test]
    fn the_four_slides_cover_the_four_sliding_states() {
        assert_eq!(FIRST_HALF_SLIDE.next, states::HALF_UP);
        assert_eq!(SECOND_HALF_SLIDE.next, states::UP);
        assert_eq!(DROP_SLIDE.next, states::LOWERED);
        assert_eq!(FULL_SLIDE.next, states::UP_FOR_GOOD);
        assert_eq!(FIRST_HALF_SLIDE.timer_range, [0.0, 2.0]);
        assert_eq!(SECOND_HALF_SLIDE.timer_range, [0.0, 2.0]);
        assert_eq!(DROP_SLIDE.timer_range, [2.0, 0.0]);
        assert_eq!(FULL_SLIDE.timer_range, [0.0, 4.0]);
        assert_eq!(FIRST_HALF_SLIDE.levels, [0.5, 0.0]);
        assert_eq!(SECOND_HALF_SLIDE.levels, [1.0, 0.5]);
        assert_eq!(DROP_SLIDE.levels, [0.5, 0.0]);
        assert_eq!(FULL_SLIDE.levels, [1.0, 0.0]);
        // Only the second half and the drop end with the stop sound.
        assert_eq!(
            [FIRST_HALF_SLIDE.stop_sound, FULL_SLIDE.stop_sound],
            [false; 2]
        );
        assert_eq!(
            [SECOND_HALF_SLIDE.stop_sound, DROP_SLIDE.stop_sound],
            [true; 2]
        );
    }

    #[test]
    fn the_actions_have_the_originals_numbers() {
        let numbers = [
            PortcullisAction::DELAY,
            PortcullisAction::STAGE_1_AND_TELL_HALF,
            PortcullisAction::DELAY_AND_STAGE_2,
            PortcullisAction::STAGE_3_AND_TELL_FULL,
            PortcullisAction::DELAY_AND_STAGE_4,
        ]
        .map(|action| action.0);
        assert_eq!(numbers, [1, 2, 3, 4, 5]);
        assert_eq!(messages::HALF_RISEN, Message(0x61));
        assert_eq!(messages::FULL_RISEN, Message(0x5D));
    }
}
