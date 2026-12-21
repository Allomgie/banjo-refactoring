//! The Mumbo pads (TU `ch/mumbo/pad.c`, overlay `chmumbopad`, 11 functions): one kind for all
//! seventeen pads on which Mumbo casts his spells.
//!
//! The pad's number ([`MumboPad`]) is stored in the actor's ids (bits 8 to 0); the first update
//! finds it from the map (and the placement order in four maps), takes the pad's model and place
//! from the ROM rows ([`MumboPadData`]) and removes a pad whose job is done. Mumbo standing on
//! it gets the tutorial texts; the cast button, when the pad's conditions hold, walks him onto
//! the pad; his arrival casts: the interrupt that starts the cast, the cast text, and a message
//! to the kind the spell works on. Four pads stay busy (the marker's bit 13) until their target
//! answers [`messages::MUMBO_PAD_FREE`].
//!
//! The satellites are [`statue`] (a statue that explodes when shot) and the three spell targets
//! in [`spells`].
//!
//! | Original | Rust |
//! |---|---|
//! | `chmumbopad_entrypoint_0` | [`MumboPadWorld::spell_target`] |
//! | `func_80800014_chmumbopad` | [`place_at_prop`] |
//! | `func_80800048_chmumbopad` | [`own_flag_set`] |
//! | `func_80800098_chmumbopad` | [`job_done`] |
//! | `func_80800140_chmumbopad` | [`first_update`], with [`pad_of_map`] |
//! | `func_8080044C_chmumbopad` | [`update`] |
//! | `func_80800514_chmumbopad` | [`on_message`] |
//! | `func_8080063C_chmumbopad` | [`walk_player_on`] |
//! | `func_80800674_chmumbopad` | [`cast`] |
//! | `func_808008CC_chmumbopad` | [`on_player`] |
//! | `chmumbopad_entrypoint_1` | [`info`], [`entry`] |
//!
//! # Equivalence decisions
//!
//! - **\[D\] The prop search's position.** The original passes the search one argument, the
//!   prop's id; the position it leaves in the second register is the one the function was
//!   given, the pointer to the local block's words 0 to 2. The search runs around the block's
//!   position as it is (zero at the first update), and the prop's position is written there.
//! - **\[D\] The services.** One method per original callee outside the overlay
//!   ([`MumboPadServices`]); what only needs the actors runs for real.
//! - **\[A\]** A pad number out of range, or a search that finds no prop, stops the port where
//!   the original reads through a table or a null pointer.

use crate::kind::{ActorInfo, KindEntry, KindState, local_mut};
use crate::state::ContentWorld;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::markers::{MarkerId, replace_prop_flag};
use bt_game_core::actors::framework::messages::{Message, send_to_actor_id};
use bt_game_core::actors::framework::props::node::NodePropRef;
use bt_game_core::actors::framework::world::ActorWorld;
use bt_game_core::actors::player::{InterruptId, InterruptReply, PlayerSlot, TransformationId};
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::subsystems::ui::intro_text::IntroPlacement;
use bt_game_core::world::manager::MapId;

pub mod spells;
pub mod statue;

/// The messages of the pads: module constants, as 0x0A has no global name (the power huts
/// import it, the pad being their sender) and 0xBB is another message in other kinds.
pub mod messages {
    use bt_game_core::actors::framework::Message;

    /// Sent to the kind a pad's cast works on (pads 3, 4 and 5).
    pub const MUMBO_CAST: Message = Message(0x0A);
    /// Sent by a target back to its pad when it is done with the pad's spell; the argument is
    /// the pad's number.
    pub const MUMBO_PAD_FREE: Message = Message(0xBB);
}

/// The pad's actor id.
pub const MUMBO_PAD: ActorId = ActorId(0x2B0);
/// The overlay `chmumbopad`'s place in the overlay table, and where the descriptor lies in it
/// (`D_80801110_chmumbopad`).
const OVERLAY: u16 = 437;
const DESCRIPTOR: u32 = 0x8080_1110;

/// The number of the first pad (the map 0xD7's).
const STARTER_PAD: u8 = 0;

/// The state number in which a pad that is stood on waits for the player to leave, and the one
/// in which it removes itself when left.
const STATE_WAITING: u32 = 1;
const STATE_BUSY: u32 = 2;
/// The animation states a pad that is left plays.
const LEAVE_ANIMATION: AnimationIndex = AnimationIndex(3);
/// The animation a pad that is still needed starts with.
const NEEDED_ANIMATION: AnimationIndex = AnimationIndex(2);
/// The alpha of a pad that is seen by someone else than Mumbo.
const GHOST_ALPHA: u32 = 0x87;
/// The transformation that is Mumbo.
const MUMBO: TransformationId = TransformationId(13);
/// The interrupt that starts Mumbo's cast.
const CAST_INTERRUPT: InterruptId = InterruptId(0x43);
/// The B button's place among the face and C buttons' counts.
const B_BUTTON: usize = 1;

/// The flag that decides whether a prop is solid (the pads' first update copies it).
const SOLID_FLAG: GameFlag = GameFlag(0x64D);

/// The texts: what Mumbo is told on a pad for the first time, the first time as another
/// transformation, and how the cast is announced.
const TEXT_OTHER_FORM: u32 = 0x11DC;
const TEXT_FIRST_PAD: u32 = 0x11DD;
const TEXT_CAST: u32 = 0x11DE;
/// The intro text's strings, which the end of the cast text starts.
const INTRO_STRINGS: u16 = 0x18BD;
/// The text a pad says when it is not ready, by what is missing: a spell not yet seen to work,
/// and the hot and cold of Hailfire Peaks.
const TEXT_NOT_YET: u32 = 0x11E9;
const TEXT_NOT_YET_LATER: u32 = 0x11EC;
/// The dialog options: the player's talk (6), a warning (0xE) and its voice.
const TALK_OPTIONS: u32 = 6;
const WARNING_OPTIONS: u32 = 0xE;
const WARNING_VOICE: i32 = 0x10;

/// A Mumbo pad's number, 0 to 16: bits 8 to 0 of the actor's ids.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MumboPad(pub u8);

impl MumboPad {
    /// The pad of an actor.
    fn of<W: ActorWorld>(world: &W, actor: ActorIndex) -> MumboPad {
        MumboPad(world.actors().get(actor).ids.kind_value() as u8)
    }

    /// Stores the pad in the actor's ids; the other bits stay.
    fn store<W: ActorWorld>(self, world: &mut W, actor: ActorIndex) {
        world
            .actors_mut()
            .get_mut(actor)
            .ids
            .set_kind_value(u32::from(self.0));
    }

    /// The row of the pad's tables.
    fn index(self) -> usize {
        usize::from(self.0)
    }
}

/// One row of the pads' table (`D_80801084_chmumbopad`): the model of the pad, and the sprite of
/// the magic its spell makes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MumboPadRow {
    /// The pad's model.
    pub model: u16,
    /// The magic effect's sprite (`D_80801086_chmumbopad`, the row's second halfword).
    pub sprite: i16,
}

/// The pads' ROM content, one entry per pad.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MumboPadData {
    /// `D_80801060_chmumbopad`: the id of the prop each pad is placed at.
    pub search_ids: Vec<i16>,
    /// `D_80801084_chmumbopad`: the model and the sprite of each pad.
    pub rows: Vec<MumboPadRow>,
    /// `D_808010C8_chmumbopad`: the flag that says Mumbo has done the pad's first cast (`None`
    /// for the original's -1).
    pub own_flags: Vec<Option<GameFlag>>,
    /// `D_808010EC_chmumbopad`: the flag that says the pad's job is done (`None` for -1).
    pub done_flags: Vec<Option<GameFlag>>,
}

/// The pad's local block: where Mumbo casts from, the prop's position (words 0 to 2).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MumboPadSpot {
    /// Words 0 to 2.
    pub cast_point: Vec3,
}

impl KindState for MumboPadSpot {}

/// What the pad's spells ask of the content: the sprite of the magic of a pad's spell
/// (`chmumbopad_entrypoint_0`). The wave 4 caller (`HealServices::spell_target`) is answered by
/// this one.
pub trait MumboPadWorld: ContentWorld {
    /// The sprite of the magic a pad's spell makes.
    ///
    /// # Panics
    ///
    /// For a pad the table has no row for.
    #[doc(alias = "chmumbopad_entrypoint_0")]
    fn spell_target(&self, pad: MumboPad) -> i16 {
        self.content().interactables.mumbo_pad.rows[pad.index()].sprite
    }
}

impl<W: ContentWorld> MumboPadWorld for W {}

/// What a pad asks of the game outside the content, one method per original callee that leaves
/// it (D-W5-41); what only needs the actors runs for real (`send_to_actor_id`, the fade and
/// active bits, the prop's solidity, the player sense).
pub trait MumboPadServices: ActorWorld {
    /// `func_800EA05C`: the map (`WorldManager::current_map`).
    fn current_map(&mut self) -> MapId;

    /// `func_800DA298`: whether a progress flag is set (`ProgressWorld::progress_flag`).
    fn progress_flag(&mut self, flag: GameFlag) -> bool;

    /// `func_800DA544`: sets a progress flag (`ProgressWorld::set_progress_flag`).
    fn set_progress_flag(&mut self, flag: GameFlag);

    /// `func_800DA564`: a counter of `bits` flag bits from `first`
    /// (`ProgressWorld::progress_counter`).
    fn progress_counter(&mut self, first: GameFlag, bits: i32) -> i32;

    /// `func_80103140`: gives the actor a model and animation (`model::set_model`; bound
    /// `ResourceWorld`).
    fn set_model(&mut self, actor: ActorIndex, model: u16, animation: u16) -> u16;

    /// `func_80103EAC`: the actor's model radius times its scale
    /// (`metrics::scaled_model_radius`; bound `ModelWorld`).
    fn scaled_model_radius(&mut self, actor: ActorIndex) -> f32;

    /// `func_80101FDC`: starts a state of an actor (`playback::start_animation`; bound
    /// `AnimationWorld + EngineWorld`).
    fn start_animation(&mut self, actor: ActorIndex, index: AnimationIndex);

    /// `func_800F54E4`: the main player (`PartyWorld::main_player`).
    fn main_player(&mut self) -> PlayerSlot;

    /// `func_800F5410`: what a player is (`PlayerWorld::transformation_of`).
    fn transformation_of(&mut self, player: PlayerSlot) -> TransformationId;

    /// `func_80015E80`: the hold frames of A, B and the four C buttons of a pad
    /// (`InputState::face_and_c_hold_frames`, reached through `ViewWorld`).
    fn face_and_c_hold_frames(&mut self, pad: usize) -> [i32; 6];

    /// `_gccubesearch_entrypoint_1`: the first node prop with an id, near a position
    /// (`prop_search::first_prop_with_id_near`; bound `SpatialState + ActorWorld`).
    fn first_prop_with_id_near(&mut self, id: i32, position: &Vec3) -> Option<NodePropRef>;

    /// `_gspropctrl_entrypoint_11`: where a node prop stands (`PropsWorld::prop_position`).
    fn prop_position(&mut self, prop: NodePropRef) -> Vec3;

    /// `func_800F7CF4`: sends a player an interrupt with a position
    /// (`requests::send_interrupt_at`; bound `SendBounds`).
    fn send_interrupt_at(
        &mut self,
        player: PlayerSlot,
        interrupt: InterruptId,
        position: &Vec3,
    ) -> InterruptReply;

    /// `func_800F7874`: calls a player to an actor's marker at a point
    /// (`requests::call_to_actor`; bound `SendBounds`); whether its state accepted it.
    fn call_to_actor(&mut self, player: PlayerSlot, actor: Option<MarkerId>, point: &Vec3) -> bool;

    /// `func_800F5FA8`: locks the player's talk button for a frame (`actions::take_talk_button`;
    /// bound `PlayersState`).
    fn take_talk_button(&mut self, player: PlayerSlot) -> bool;

    /// `func_800C067C`: ends the dialog `id` if it is the one running (`dialog::end_dialog_if`;
    /// bound `DialogState + DialogWorld`).
    fn end_dialog_if(&mut self, id: i32) -> bool;

    /// `func_800C0638`: whether a dialog runs (`DialogWorld::dialog_active`).
    fn dialog_active(&mut self) -> bool;

    /// `_subaddiedialog_entrypoint_11`: starts a dialog spoken by a marker, with the camera at a
    /// point (the last argument is the voice).
    fn say(&mut self, owner: MarkerId, text: u32, options: u32, position: &Vec3, voice: i32);

    /// `_chintrotext_entrypoint_1`: spawns an intro text (`UiWorld::show_intro_text`).
    fn show_intro_text(&mut self, strings: u16, index: i16, timing: u8, placement: IntroPlacement);
}

/// What the pad's functions need of the game: the services and the content's state.
pub trait MumboPadKindWorld: MumboPadServices + ContentWorld {}

impl<W: MumboPadServices + ContentWorld> MumboPadKindWorld for W {}

/// What all the kinds of the pads' family need of the game: the pad's own services, the
/// statue's and the spells'.
pub trait MumboPadFamilyWorld:
    MumboPadKindWorld + statue::StatueServices + spells::SpellWorld
{
}

impl<W: MumboPadKindWorld + statue::StatueServices + spells::SpellWorld> MumboPadFamilyWorld for W {}

/// The kinds of the family, each with the actor id it is registered under: the pad, its statue
/// and the three spells.
pub fn mumbo_pad_kinds<W: MumboPadFamilyWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![
        (MUMBO_PAD, entry::<W>()),
        (statue::PAD_STATUE, statue::entry::<W>()),
        (
            spells::enlarge_platform::SWAMP_PLATFORM,
            spells::enlarge_platform::entry::<W>(),
        ),
        (
            spells::life_force::LIFE_FORCE_SPELL,
            spells::life_force::entry::<W>(),
        ),
        (
            spells::oxygenate::SUNLIGHT_SPELL,
            spells::oxygenate::entry::<W>(),
        ),
    ]
}

/// The pad's entry for the registry.
pub fn entry<W: MumboPadKindWorld>() -> KindEntry<W> {
    KindEntry {
        data: super::kind_data(OVERLAY, DESCRIPTOR),
        info: info::<W>,
    }
}

/// The pad's descriptor: the hooks of this module.
#[doc(alias = "chmumbopad_entrypoint_1")]
pub fn info<W: MumboPadKindWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W> as ActorHook<W>),
        first_update: Some(first_update::<W> as ActorHook<W>),
        on_message: Some(on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The pad's place: the prop with the search id, near the cast point, and the prop's position
/// is the new cast point.
///
/// # Panics
///
/// If no prop has the id (the original reads through a null pointer).
#[doc(alias = "func_80800014_chmumbopad")]
pub fn place_at_prop<W: MumboPadKindWorld>(world: &mut W, actor: ActorIndex, search_id: i16) {
    let near = local_mut::<W, MumboPadSpot>(world, actor).cast_point;
    let prop = world
        .first_prop_with_id_near(i32::from(search_id), &near)
        .expect("a pad's prop exists");
    let position = world.prop_position(prop);
    local_mut::<W, MumboPadSpot>(world, actor).cast_point = position;
}

/// Whether the flag of the pad's first cast is set; a pad without one has not been cast on.
///
/// # Panics
///
/// For a pad the table has no row for.
#[doc(alias = "func_80800048_chmumbopad")]
pub fn own_flag_set<W: MumboPadKindWorld>(world: &mut W, actor: ActorIndex) -> bool {
    let pad = MumboPad::of(world, actor);
    match world.content().interactables.mumbo_pad.own_flags[pad.index()] {
        Some(flag) => world.progress_flag(flag),
        None => false,
    }
}

/// Whether the pad's job is done: pad 12 needs two flags, pad 13 a counter, the others their
/// flag from the table (a pad without one is never done).
///
/// # Panics
///
/// For a pad the table has no row for.
#[doc(alias = "func_80800098_chmumbopad")]
pub fn job_done<W: MumboPadKindWorld>(world: &mut W, actor: ActorIndex) -> bool {
    let pad = MumboPad::of(world, actor);
    match pad.0 {
        12 => world.progress_flag(GameFlag(0x358)) && world.progress_flag(GameFlag(0x359)),
        13 => world.progress_counter(GameFlag(0x1CA), 2) != 0,
        _ => match world.content().interactables.mumbo_pad.done_flags[pad.index()] {
            Some(flag) => world.progress_flag(flag),
            None => false,
        },
    }
}

/// The pad's number from the map the pad is in: the maps that have one pad give its number, a
/// few tell two (or three) pads apart by the pad's placement number or a flag. A map that has no
/// pad of this kind leaves the number as it was.
#[doc(alias = "func_80800140_chmumbopad")]
pub fn pad_of_map<W: MumboPadKindWorld>(world: &mut W, actor: ActorIndex) -> Option<MumboPad> {
    let placement = world.actors().get(actor).ids.placement();
    let pad = match world.current_map().0 {
        0xB8 => 2,
        0xC7 => 1,
        0xD6 => {
            if placement == 0xB4 {
                5
            } else {
                4
            }
        }
        0xD7 => STARTER_PAD,
        0xE6 => 3,
        0x107 => 0xA,
        0x10B => 0xB,
        0x112 => {
            if placement == 0x5D {
                8
            } else {
                9
            }
        }
        0x118 => 7,
        0x128 => {
            if placement == 0x144 {
                0xD
            } else if world.progress_flag(GameFlag(0x376)) {
                0xF
            } else {
                0xE
            }
        }
        0x136 => 0xC,
        0x155 => 0x10,
        0x1A7 => 6,
        _ => return None,
    };
    Some(MumboPad(pad))
}

/// The first update: the pad's number, model and prop; solid as the flag says. A pad whose job
/// is done is deleted unless the player stands on it (then it leaves with its animation); the
/// pad is put at its prop, and for anyone but Mumbo it is seen faintly.
///
/// # Panics
///
/// For a pad the tables have no row for, or a pad without a prop.
#[doc(alias = "func_80800140_chmumbopad")]
pub fn first_update<W: MumboPadKindWorld>(world: &mut W, actor: ActorIndex) {
    if let Some(pad) = pad_of_map(world, actor) {
        pad.store(world, actor);
    }
    let pad = MumboPad::of(world, actor);
    let row = world.content().interactables.mumbo_pad.rows[pad.index()];
    let marker = world
        .actors()
        .get(actor)
        .marker
        .expect("a pad has a marker");
    let animation = world.markers().get(marker).animation;
    world.set_model(actor, row.model, animation);
    let solid = world.progress_flag(SOLID_FLAG);
    replace_prop_flag(world, actor, solid);
    if job_done(world, actor) {
        let radius = truncate_to_i32(world.scaled_model_radius(actor));
        let position = world.actors().get(actor).position;
        if world
            .framework()
            .player_sense
            .player_within_circle(&position, radius)
        {
            world.start_animation(actor, NEEDED_ANIMATION);
        } else {
            world.framework_mut().mark_for_deletion(actor);
            return;
        }
    }
    let search_id = world.content().interactables.mumbo_pad.search_ids[pad.index()];
    place_at_prop(world, actor, search_id);
    let main = world.main_player();
    if world.transformation_of(main) != MUMBO {
        world
            .actors_mut()
            .get_mut(actor)
            .set_alpha_and_stop_fade(GHOST_ALPHA);
    }
}

/// A frame: a pad that is left (the bit that says Mumbo stands on it is clear) goes inactive,
/// and when its job is done, or it is the second kind, fades out and starts its leaving
/// animation; the bit is cleared for the next frame.
#[doc(alias = "func_8080044C_chmumbopad")]
pub fn update<W: MumboPadKindWorld>(world: &mut W, actor: ActorIndex) {
    let state = world.actors().get(actor).territory.kind_state();
    match state {
        STATE_WAITING => {
            if !world.actors().get(actor).behaviour.kind_behaviour_bit_29() {
                world.actors_mut().get_mut(actor).set_active(false);
                if job_done(world, actor) {
                    leave(world, actor);
                }
            }
        }
        STATE_BUSY => {
            if !world.actors().get(actor).behaviour.kind_behaviour_bit_29() {
                leave(world, actor);
            }
        }
        _ => return,
    }
    world
        .actors_mut()
        .get_mut(actor)
        .behaviour
        .set_kind_behaviour_bit_29(false);
}

/// The pad fades out, to be deleted, and plays its leaving animation.
fn leave<W: MumboPadKindWorld>(world: &mut W, actor: ActorIndex) {
    world
        .actors_mut()
        .get_mut(actor)
        .start_fade_out_and_delete();
    world.start_animation(actor, LEAVE_ANIMATION);
}

/// The messages: the player standing on the pad (`STOOD_ON_TALK`) is looked after by
/// [`on_player`] unless the cast text is pending, Mumbo is on the pad already or the pad is
/// busy; the arrival (`PLAYER_NOTICE`) casts; `MUMBO_PAD_FREE` for this pad frees it; the end
/// of the cast text (`DIALOG_ENDED`, its text in the argument's high halfword) starts the
/// intro text. The answer is 1 for the first three, 0 for the others.
///
/// # Panics
///
/// As the functions it calls.
#[doc(alias = "func_80800514_chmumbopad")]
pub fn on_message<W: MumboPadKindWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::STOOD_ON_TALK => {
            let (intro_pending, on_pad, marker) = {
                let this = world.actors().get(actor);
                (
                    this.lifecycle.kind_latch_2(),
                    this.behaviour.kind_behaviour_bit_29(),
                    this.marker.expect("a pad has a marker"),
                )
            };
            if !intro_pending && !on_pad && !world.markers().get(marker).packed.marker_bit_13() {
                on_player(world, actor, PlayerSlot(argument));
            }
            world.actors_mut().get_mut(actor).set_active(true);
            1
        }
        Message::PLAYER_NOTICE => {
            cast(world, actor, PlayerSlot(argument));
            1
        }
        messages::MUMBO_PAD_FREE => {
            if argument == MumboPad::of(world, actor).0 as i32 {
                let marker = world
                    .actors()
                    .get(actor)
                    .marker
                    .expect("a pad has a marker");
                world
                    .markers_mut()
                    .get_mut(marker)
                    .packed
                    .set_marker_bit_13(false);
            }
            1
        }
        Message::DIALOG_ENDED => {
            if (argument >> 16) as i16 == TEXT_CAST as i16 {
                let pad = MumboPad::of(world, actor);
                world.show_intro_text(
                    INTRO_STRINGS,
                    i16::from(pad.0),
                    0,
                    IntroPlacement::UpperHalf,
                );
                world
                    .actors_mut()
                    .get_mut(actor)
                    .lifecycle
                    .set_kind_latch_2(false);
            }
            0
        }
        _ => 0,
    }
}

/// Walks the player onto the pad: calls it to the pad's marker and position, and holds its talk
/// button for a frame.
#[doc(alias = "func_8080063C_chmumbopad")]
pub fn walk_player_on<W: MumboPadKindWorld>(world: &mut W, actor: ActorIndex, player: PlayerSlot) {
    let (marker, position) = {
        let this = world.actors().get(actor);
        (this.marker, this.position)
    };
    world.call_to_actor(player, marker, &position);
    world.take_talk_button(player);
}

/// What a pad's cast sends: the kind it works on, the message, and the argument.
fn cast_target(pad: MumboPad) -> Option<(i32, Message, i32)> {
    use messages::MUMBO_CAST;
    let spell = Message::MUMBO_SPELL;
    Some(match pad.0 {
        3 => (0x337, MUMBO_CAST, 0),
        4 => (0x39D, MUMBO_CAST, 0),
        5 => (0x39C, MUMBO_CAST, 0),
        6 => (0x297, spell, 0),
        7 => (0x292, spell, 0),
        8 => (0x28E, spell, 8),
        9 => (0x28D, spell, 9),
        10 => (0x3F5, spell, 0),
        11 => (0x3EE, spell, 0),
        12 => (0x40E, spell, 0xC),
        13 => (0x346, spell, 0),
        14 => (0x45A, spell, 0),
        15 => (0x457, spell, 0),
        16 => (0x4D8, spell, 0),
        _ => return None,
    })
}

/// The cast, when Mumbo has walked onto the pad: the interrupt that starts it, the cast text if
/// the pad's first cast has not been done, the cast's latches, and the message to the kind the
/// spell works on. The pads that need no answer (2 and 9 to 12) are free at once; the others
/// stay busy until their target answers.
///
/// # Panics
///
/// For a pad the tables have no row for.
#[doc(alias = "func_80800674_chmumbopad")]
pub fn cast<W: MumboPadKindWorld>(world: &mut W, actor: ActorIndex, player: PlayerSlot) {
    let cast_point = local_mut::<W, MumboPadSpot>(world, actor).cast_point;
    world.send_interrupt_at(player, CAST_INTERRUPT, &cast_point);
    world.end_dialog_if(TEXT_FIRST_PAD as i32);
    if !own_flag_set(world, actor) {
        let (marker, position) = {
            let this = world.actors().get(actor);
            (this.marker.expect("a pad has a marker"), this.position)
        };
        world.say(marker, TEXT_CAST, TALK_OPTIONS, &position, 0);
        world
            .actors_mut()
            .get_mut(actor)
            .lifecycle
            .set_kind_latch_2(true);
    }
    {
        let this = world.actors_mut().get_mut(actor);
        this.lifecycle.set_kind_latch(true);
        this.behaviour.set_talk_latched(false);
    }
    world.end_dialog_if(TEXT_FIRST_PAD as i32);
    let pad = MumboPad::of(world, actor);
    if let Some((target, message, argument)) = cast_target(pad) {
        send_to_actor_id(world, target, message, argument);
    }
    if matches!(pad.0, 2 | 9..=12) {
        world
            .actors_mut()
            .get_mut(actor)
            .lifecycle
            .set_kind_latch(false);
    }
    let this = world.actors().get(actor);
    let busy = !this.lifecycle.kind_latch();
    let marker = this.marker.expect("a pad has a marker");
    world
        .markers_mut()
        .get_mut(marker)
        .packed
        .set_marker_bit_13(busy);
}

/// What the pad does when the player's talk reaches it: only Mumbo is told the pad's tale, and
/// only a Mumbo whose B button was just pressed and whose cast the pad's conditions allow is
/// walked onto the pad; a pad that is not ready says why, once.
///
/// # Panics
///
/// For a pad the tables have no row for.
#[doc(alias = "func_808008CC_chmumbopad")]
pub fn on_player<W: MumboPadKindWorld>(world: &mut W, actor: ActorIndex, player: PlayerSlot) {
    if world.main_player() != player {
        return;
    }
    let (marker, position) = {
        let this = world.actors().get(actor);
        (this.marker.expect("a pad has a marker"), this.position)
    };
    if world.transformation_of(player) != MUMBO {
        if !world.progress_flag(GameFlag(0x9A)) {
            world.set_progress_flag(GameFlag(0x9A));
            world.say(marker, TEXT_OTHER_FORM, TALK_OPTIONS, &position, 0);
        }
        return;
    }
    let frames = world.face_and_c_hold_frames(0);
    world
        .actors_mut()
        .get_mut(actor)
        .behaviour
        .set_kind_behaviour_bit_29(true);
    if !world.progress_flag(GameFlag(0x9B)) {
        world.set_progress_flag(GameFlag(0x9B));
        world.say(marker, TEXT_FIRST_PAD, TALK_OPTIONS, &position, 0);
    }
    if frames[B_BUTTON] != 1
        || world.actors().get(actor).lifecycle.kind_latch()
        || world.progress_flag(GameFlag::MUMBO_SPELL_ASKED)
    {
        return;
    }
    let pad = MumboPad::of(world, actor);
    let verdict = match pad.0 {
        0 => walk_unless(world.progress_flag(GameFlag(0x95))),
        1 => walk_unless(world.progress_counter(GameFlag(0x4FC), 4) != 0),
        2..=5 | 9 => Verdict::Walk,
        6 => walk_unless(world.progress_flag(GameFlag(0xE9))),
        7 => walk_unless(world.progress_flag(GameFlag(0x15F))),
        8 => walk_unless(world.progress_flag(GameFlag(0x160))),
        10 => {
            if world.progress_flag(GameFlag(0xA06)) {
                Verdict::Stay
            } else if world.progress_flag(GameFlag(0xA05)) {
                Verdict::Warn(TEXT_NOT_YET)
            } else {
                Verdict::Walk
            }
        }
        11 => {
            if world.progress_flag(GameFlag(0xA05)) || world.progress_flag(GameFlag(0x329)) {
                Verdict::Stay
            } else if world.progress_flag(GameFlag(0xA06)) {
                Verdict::Warn(TEXT_NOT_YET)
            } else {
                Verdict::Walk
            }
        }
        12 => walk_unless(
            world.progress_flag(GameFlag(0x1E1))
                && world.progress_flag(GameFlag(0x358))
                && world.progress_flag(GameFlag(0x359))
                && world.progress_flag(GameFlag(0x35A)),
        ),
        13 => walk_unless(world.progress_counter(GameFlag(0x1CA), 2) != 0),
        14 => {
            if world.progress_flag(GameFlag(0x375)) && !world.progress_flag(GameFlag(0x376)) {
                Verdict::Walk
            } else {
                Verdict::Warn(TEXT_NOT_YET_LATER)
            }
        }
        15 => {
            if !world.progress_flag(GameFlag(0x373)) && world.progress_flag(GameFlag(0x6B4)) {
                Verdict::Walk
            } else {
                Verdict::Warn(TEXT_NOT_YET_LATER)
            }
        }
        16 => return on_cliff_top(world, actor, player),
        _ => return,
    };
    match verdict {
        Verdict::Walk => walk_player_on(world, actor, player),
        Verdict::Warn(text) => warn(world, actor, text),
        Verdict::Stay => {}
    }
}

/// What a pad does with Mumbo's cast button.
enum Verdict {
    /// Walk him onto the pad.
    Walk,
    /// Say why the pad is not ready (once).
    Warn(u32),
    /// Nothing.
    Stay,
}

/// A pad that is walked on unless its condition (the job done, the spell seen) holds.
fn walk_unless(done: bool) -> Verdict {
    if done { Verdict::Stay } else { Verdict::Walk }
}

/// The pad says why it is not ready: once, as its warning latch says.
fn warn<W: MumboPadKindWorld>(world: &mut W, actor: ActorIndex, text: u32) {
    if world.actors().get(actor).behaviour.talk_latched() {
        return;
    }
    let (marker, position) = {
        let this = world.actors_mut().get_mut(actor);
        this.behaviour.set_talk_latched(true);
        (this.marker.expect("a pad has a marker"), this.position)
    };
    world.say(marker, text, WARNING_OPTIONS, &position, WARNING_VOICE);
}

/// The last pad (Cliff Top): while no dialog runs, Mumbo who has learnt the spell is walked on
/// when the child is sick; otherwise the pad's two texts are said once each, the second time
/// the first of them.
fn on_cliff_top<W: MumboPadKindWorld>(world: &mut W, actor: ActorIndex, player: PlayerSlot) {
    let (marker, position) = {
        let this = world.actors().get(actor);
        (this.marker.expect("a pad has a marker"), this.position)
    };
    let child_sick =
        world.progress_flag(GameFlag(0x4F3)) && !world.progress_flag(GameFlag::CHILD_HEALED);
    if world.dialog_active() {
        return;
    }
    if child_sick {
        if world.progress_flag(GameFlag::HEAL_SPELL_LEARNT) {
            walk_player_on(world, actor, player);
            return;
        }
        say_once(world, marker, &position, GameFlag(0x6DB), (0x150F, 0x150E));
    } else {
        say_once(world, marker, &position, GameFlag(0x6DC), (0x150C, 0x150D));
    }
}

/// Says the first text and sets the flag; with the flag set already, the second.
fn say_once<W: MumboPadKindWorld>(
    world: &mut W,
    marker: MarkerId,
    position: &Vec3,
    flag: GameFlag,
    (first, again): (u32, u32),
) {
    if world.progress_flag(flag) {
        world.say(marker, again, WARNING_OPTIONS, position, WARNING_VOICE);
    } else {
        world.say(marker, first, WARNING_OPTIONS, position, WARNING_VOICE);
        world.set_progress_flag(flag);
    }
}

#[cfg(test)]
mod tests {
    use super::messages::{MUMBO_CAST, MUMBO_PAD_FREE};
    use super::*;

    /// The messages the pad sends and receives: the original's numbers.
    #[test]
    fn the_pad_messages_have_the_originals_numbers() {
        assert_eq!(MUMBO_CAST, Message(0x0A));
        assert_eq!(MUMBO_PAD_FREE, Message(0xBB));
        assert_eq!(Message::MUMBO_SPELL, Message(0x4B));
    }

    /// The target of every pad's cast (the table of `func_80800674_chmumbopad`; the pads 0 to 2
    /// cast nothing). The oracle cannot deliver the message (the real sender would run the
    /// target's hook), so the table is pinned here.
    #[test]
    fn the_cast_targets_are_the_originals() {
        let cast = Message::MUMBO_SPELL;
        let table = [
            (3, 0x337, MUMBO_CAST, 0),
            (4, 0x39D, MUMBO_CAST, 0),
            (5, 0x39C, MUMBO_CAST, 0),
            (6, 0x297, cast, 0),
            (7, 0x292, cast, 0),
            (8, 0x28E, cast, 8),
            (9, 0x28D, cast, 9),
            (10, 0x3F5, cast, 0),
            (11, 0x3EE, cast, 0),
            (12, 0x40E, cast, 0xC),
            (13, 0x346, cast, 0),
            (14, 0x45A, cast, 0),
            (15, 0x457, cast, 0),
            (16, 0x4D8, cast, 0),
        ];
        for (pad, id, message, argument) in table {
            assert_eq!(cast_target(MumboPad(pad)), Some((id, message, argument)));
        }
        for pad in [0, 1, 2, 17, 255] {
            assert_eq!(cast_target(MumboPad(pad)), None);
        }
    }

    /// The kind's number and overlay.
    #[test]
    fn the_kind_is_the_originals() {
        assert_eq!(MUMBO_PAD, ActorId(0x2B0));
        assert_eq!((OVERLAY, DESCRIPTOR), (437, 0x8080_1110));
    }
}
