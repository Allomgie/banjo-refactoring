//! `actors::transformations::golden_goliath::statue` (TU `ch/gold/statue.c`, overlay
//! `chgoldstatue`): the golden statue actor of Mayahem Temple. Mumbo's magic wraps it while the
//! spell runs (an effect of 45 sparkles in the kind's data block 1), it wakes up, hands control
//! to the player as the Golden Goliath (interrupt 0x3F at its position), then stands in and tells
//! the goliath by interrupt 0x82, each frame the player is in its territory, that he is back at it.
//!
//! The states of the kind (`unk70_10`): 1 waiting, 2 awake, 3 and 4 the spell (the first time,
//! and again once game flag 0x57C is set), 5 handing over, 6 standing in, 7 in a cutscene.
//!
//! The shape follows the spell bag ([`spell_bag`](crate::subsystems::effects::mumbo_magic::spell_bag)):
//!
//! - **\[E\]** The services the kind asks beyond the effect's and the framework's are
//!   [`StatueServices`]'s, one method per original callee; the actor's own fields are the
//!   framework's ([`ActorWorld`](crate::actors::framework::world::ActorWorld)), the effect's block
//!   is [`MagicBlocks`](crate::subsystems::effects::mumbo_magic::effect::MagicBlocks)'s, and the
//!   model's draw is [`EffectActorWorld::draw_actor_model`].
//! - **\[D\]** The descriptor's data (the marker kind, the model, the animation table, the flags and
//!   the generic hooks `func_80105834` and `func_80107C2C`) is initialised data of the build
//!   (`bt_game`'s registration): [`golden_statue_entry`] sets the actor id, the update, the draw
//!   and the first update.
//! - **\[D\]** The sound descriptions, the time lists and the vectors the original names by symbol
//!   (`D_80800890_chgoldstatue` and the like) are ROM content (O14): [`StatueSound`],
//!   [`StatueTimes`] and [`StatueVector`] name them, the world resolves them.
//! - **\[E\]** The loop sound's source is kept in the low nine bits of the word at +0x6C, where the
//!   original stores it (`unk6C_0`: the neutral bits of [`ActorIds`](crate::actors::framework::flags::ActorIds)).
//! - **\[G\]** A statue in the magic frame whose block 1 has no effect (the original reads through
//!   NULL) panics, with a unique message (a DEVIATIONS row).

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::draw::DrawHook;
use crate::actors::framework::kind::{ActorId, ActorInfo};
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::messages::Message;
use crate::actors::player::effects::freeze::EffectActorWorld;
use crate::actors::player::{InterruptId, PlayerSlot};
use crate::subsystems::camera::pod::PodFlags;
use crate::subsystems::effects::mumbo_magic::effect::{
    MagicBounds, create_magic_effect, draw_magic_effect, fade_in_magic_effect, free_magic_effect,
    reset_magic_effect, update_magic_column, update_magic_effect, update_magic_sphere,
    with_magic_effect,
};
use crate::subsystems::progress::GameFlag;
use bt_audio::sfx::SourceId;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec3::Vec3;
use bt_render::gfx::display_list::DisplayList;

/// The id of the golden statue's actor.
pub const GOLDEN_STATUE: ActorId = ActorId(0x163);
/// The data block of the actor that holds the effect.
const EFFECT_BLOCK: u32 = 1;
/// The sparkles of the effect.
const SPARKLES: i32 = 45;
/// The model the awake statue changes to.
const AWAKE_MODEL: u16 = 0x673;
/// The pad of Mumbo's spell whose sprite the effect has (`_chmumbopad_entrypoint_0(2)`).
const SPELL_PAD: i32 = 2;
/// The game flag set once the spell has been seen (the second time takes the short way).
const SUMMONED_BEFORE: GameFlag = GameFlag(0x57C);
/// The game flag set while the spell is being cast (the statue wakes up).
const SPELL_CAST: GameFlag = GameFlag(0x9DE);
/// The game flag set while the spell runs out.
const SPELL_DONE: GameFlag = GameFlag(0x9DF);
/// The actor id the awake statue tells (`func_80101180`'s first argument).
const CUTSCENE_PROP: i32 = 0x2B0;
/// The message it sends.
const AWAKE_MESSAGE: Message = Message(0xBB);
/// The transformation that is the Golden Goliath.
const GOLDEN_GOLIATH_TRANSFORMATION: i32 = 0xE;
/// The control lock the awake statue puts on the main player.
const CONTROL_LOCK: i32 = 2;
/// The bone of the statue's model the magic column rises from.
const MAGIC_BONE: i32 = 2;
/// The low nine bits of the word at +0x6C, where the loop sound's source is kept.
const LOOP_SOURCE_BITS: u32 = 0x1FF;

/// T3 \[O2\]. The statue's states (`unk70_10`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatueState {
    /// 1: waiting for the spell.
    Waiting = 1,
    /// 2: awake, wrapped in the magic.
    Awake = 2,
    /// 3: the spell, the first time.
    SpellFirst = 3,
    /// 4: the spell again.
    SpellAgain = 4,
    /// 5: handing over to the player.
    HandOver = 5,
    /// 6: standing in while the form is active.
    StandIn = 6,
    /// 7: in a cutscene.
    Cutscene = 7,
}

impl StatueState {
    /// The state of the actor's state number; none for a number the kind does not name.
    pub fn of(number: u32) -> Option<Self> {
        match number {
            1 => Some(Self::Waiting),
            2 => Some(Self::Awake),
            3 => Some(Self::SpellFirst),
            4 => Some(Self::SpellAgain),
            5 => Some(Self::HandOver),
            6 => Some(Self::StandIn),
            7 => Some(Self::Cutscene),
            _ => None,
        }
    }
}

/// The kind's sound descriptions (ROM content named by symbol, O14).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatueSound {
    /// `D_80800890_chgoldstatue`: the one-shot at 0.38 seconds.
    ShotFirst,
    /// `D_808008A0_chgoldstatue`.
    ShotSecond,
    /// `D_808008B8_chgoldstatue`.
    ShotThird,
    /// `D_80800968_chgoldstatue`: the loop's first description.
    LoopFirst,
    /// `D_8080097C_chgoldstatue`: the loop's second description.
    LoopSecond,
}

/// The kind's lists of animation times (ROM content named by symbol, O14).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatueTimes {
    /// `D_80800940_chgoldstatue`.
    First,
    /// `D_80800954_chgoldstatue`.
    Second,
}

/// The kind's vectors (ROM content named by symbol, O14).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatueVector {
    /// `D_80800910_chgoldstatue`: the rotation of the magic's points.
    Zero,
    /// `D_8080091C_chgoldstatue`: the upper column's centre.
    Up,
    /// `D_80800928_chgoldstatue`: the sphere's centre.
    Mid,
    /// `D_80800934_chgoldstatue`: the lower column's centre.
    Down,
}

/// What the statue asks of the rest of the game, one method per original callee.
pub trait StatueServices {
    /// `_chmumbopad_entrypoint_0`. The sprite of the spell's pad.
    fn spell_target(&mut self, pad: i32) -> i32;
    /// `func_800DA298`. A game flag.
    fn game_flag(&mut self, flag: GameFlag) -> bool;
    /// `func_800DA3B8`. Sets a game flag to a value.
    fn set_game_flag_to(&mut self, flag: GameFlag, on: bool);
    /// `func_800DA544`. Sets a game flag.
    fn set_game_flag(&mut self, flag: GameFlag);
    /// `func_800DA524`. Clears a game flag.
    fn clear_game_flag(&mut self, flag: GameFlag);
    /// `func_80102424`. Starts the animation of a state number (the original's callee stores the
    /// number as the state).
    fn play_animation(&mut self, actor: ActorIndex, state: i32);
    /// `_subaddieDll_entrypoint_4`. Turns the kit's model handling on.
    fn enable_kit_model(&mut self, actor: ActorIndex, enable: bool);
    /// `func_801032B0`. Changes the actor's model, keeping the animation; the third argument is
    /// the field of the actor's marker the original reads.
    fn set_model_keeping_animation(&mut self, actor: ActorIndex, model: u16);
    /// `_capod_entrypoint_13`. Enters the main camera's pod with a node camera that tracks the
    /// marker.
    fn enter_node_camera(&mut self, track: MarkerId, node: i32, flags: PodFlags);
    /// `_capod_entrypoint_14`. Releases the main camera's pod.
    fn release_pod(&mut self);
    /// `func_80101180`. Sends a message to every actor with an id.
    fn send_to_actor_id(&mut self, actor_id: i32, message: Message, argument: i32);
    /// `func_80090734`. Locks the main player's control, with a target.
    fn lock_main_player_at(&mut self, lock: i32, position: &Vec3);
    /// `func_800F7D38`. Sends an interrupt with a position and a value.
    fn send_interrupt_at_with_value(
        &mut self,
        player: PlayerSlot,
        interrupt: InterruptId,
        position: &Vec3,
        value: f32,
    );
    /// `func_800F7B9C`. Sends an interrupt to a player.
    fn send_interrupt(&mut self, player: PlayerSlot, interrupt: InterruptId);
    /// `func_8010381C`. Releases the actor's resources.
    fn release_resources(&mut self, actor: ActorIndex);
    /// `_subaddieDll_entrypoint_1`. The kit's route at the actor's position (the result is unused).
    fn route_at_position(&mut self, actor: ActorIndex);
    /// `func_8010D278`. The main player's transformation.
    fn main_player_transformation(&mut self) -> i32;
    /// `_glcutDll_entrypoint_20`. Whether the cutscene director has a cutscene for the statue.
    fn cutscene_started(&mut self) -> bool;
    /// `_chglowbo_entrypoint_6`. Tells the glowbo that the spell is near its end.
    fn glowbo_appears(&mut self);
    /// `_subaddieskeleton_entrypoint_2`. Where a bone of the marker's skeleton is.
    fn bone_position(&mut self, marker: MarkerId, bone: i32) -> Vec3;
    /// `func_80101E14`. Whether the actor's animation passed a time this frame.
    fn has_passed(&mut self, actor: ActorIndex, time: f32) -> bool;
    /// `func_80101F24`. The actor's animation timer.
    fn animation_timer(&mut self, actor: ActorIndex) -> f32;
    /// `func_80101E4C`. Whether the actor's animation passed one of a list of times.
    fn first_passed(&mut self, actor: ActorIndex, times: StatueTimes) -> bool;
    /// `func_80101DDC`. Whether the actor's animation stopped.
    fn is_stopped(&mut self, actor: ActorIndex) -> bool;
    /// `_subaddieaudioquick_entrypoint_2`. A one-shot sound at a position.
    fn play_one_shot(&mut self, actor: ActorIndex, position: &Vec3, sound: StatueSound);
    /// `_subaddieaudioquick_entrypoint_3`. A one-shot sound at a position, from a time on.
    fn play_one_shot_from(
        &mut self,
        actor: ActorIndex,
        position: &Vec3,
        sound: StatueSound,
        time: f32,
    );
    /// `_subaddieaudioloop_entrypoint_4`. Starts, keeps or stops the actor's loop sound.
    fn update_loop_sound(
        &mut self,
        actor: ActorIndex,
        position: &Vec3,
        enable: bool,
        sound: StatueSound,
    );
    /// `_subaddieaudioloop_entrypoint_7`. Starts, keeps or stops a loop sound source; the source
    /// afterwards (0 for none).
    fn update_source(
        &mut self,
        source: Option<SourceId>,
        position: &Vec3,
        enable: bool,
        sound: StatueSound,
        positional: bool,
    ) -> Option<SourceId>;
    /// `func_800DF5D8`. Sets the environment colour of the draw.
    fn set_environment_colour(&mut self, red: i32, green: i32, blue: i32, alpha: i32);
    /// `_sudeflect_entrypoint_1`. Pushes a position out of a cylinder (in place).
    fn keep_out_of_cylinder(
        &mut self,
        position: &mut Vec3,
        radius: f32,
        bottom: f32,
        top: f32,
        mask: i32,
    );
    /// `func_8010C500`. Whether the main player is in the actor's territory.
    fn player_in_territory(&mut self, actor: ActorIndex) -> bool;
    /// One of the kind's ROM vectors.
    fn vector(&mut self, which: StatueVector) -> Vec3;
}

/// What the statue functions need of the world (plan T5).
pub trait StatueBounds: MagicBounds + EffectActorWorld + StatueServices {}

impl<W> StatueBounds for W where W: MagicBounds + EffectActorWorld + StatueServices {}

/// K1. The statue's descriptor (`chgoldstatue_entrypoint_0`, `D_80800990_chgoldstatue`): its id
/// and its hooks, the update, the draw and the first update. The rest of the descriptor is
/// initialised data of the build (`bt_game`'s registration).
#[doc(alias = "chgoldstatue_entrypoint_0")]
pub fn golden_statue_entry<W: StatueBounds>() -> ActorInfo<W> {
    let draw: DrawHook<W> = statue_draw::<W>;
    ActorInfo {
        actor_id: GOLDEN_STATUE,
        update: Some(statue_update::<W>),
        draw: Some(draw),
        first_update: Some(statue_first_update::<W>),
        ..ActorInfo::default()
    }
}

/// The marker of an actor.
///
/// # Panics
///
/// If the actor has none (the original reads the marker through the actor's first word).
fn marker_of<W: StatueBounds>(world: &W, actor: ActorIndex) -> MarkerId {
    world
        .actors()
        .get(actor)
        .marker
        .expect("the golden statue has a marker")
}

/// K2. Wraps the statue in the magic: an effect of 45 sparkles with the spell's sprite, reset, at
/// a scale of 0.65, fading in over three seconds the first time (flag 0x57C clear), a quarter of a
/// second after.
#[doc(alias = "func_80800000_chgoldstatue")]
pub fn wrap_in_magic<W: StatueBounds>(world: &mut W, actor: ActorIndex) {
    let sprite = world.spell_target(SPELL_PAD) as i16;
    create_magic_effect(world, actor, EFFECT_BLOCK, SPARKLES, sprite);
    world
        .magic_effect_mut(actor, EFFECT_BLOCK)
        .expect("the golden statue's effect is made");
    with_magic_effect(world, actor, EFFECT_BLOCK, |world, effect| {
        reset_magic_effect(world, effect);
        effect.set_scale(0.65);
        let first_time = !world.game_flag(SUMMONED_BEFORE);
        effect.begin_fade_in(if first_time { 3.0 } else { 0.25 });
    });
}

/// K2. Takes the magic off the statue: the effect is freed.
#[doc(alias = "func_80800094_chgoldstatue")]
pub fn unwrap_magic<W: StatueBounds>(world: &mut W, actor: ActorIndex) {
    free_magic_effect(world, actor, EFFECT_BLOCK);
}

/// K3. Draws the statue: its model, and the magic's effect (when it has one) with the environment
/// colour's green raised by the effect's alpha.
#[doc(alias = "func_808000B4_chgoldstatue")]
pub fn statue_draw<W: StatueBounds>(world: &mut W, actor: ActorIndex, gfx: &mut DisplayList) {
    let has_effect = world.magic_effect_mut(actor, EFFECT_BLOCK).is_some();
    world.draw_actor_model(actor, gfx);
    if has_effect {
        let level = with_magic_effect(world, actor, EFFECT_BLOCK, |world, effect| {
            let level = effect.alpha();
            draw_magic_effect(world, effect, gfx);
            level
        });
        world.set_environment_colour(
            0xFF,
            truncate_to_i32(level as f32 * 0.5 + 128.0),
            0xFF,
            0xFF,
        );
    }
}

/// K4. Puts the statue in a state (the animation's start) and does the state's entry work: waking
/// up wraps it in the magic and takes the camera; the first spell sets flag 0x57C; the hand-over
/// gives control to the player; standing in and the cutscene change the model or release.
///
/// The original switches on the actor's state number as the animation's start has stored it, not
/// on its argument.
#[doc(alias = "func_80800150_chgoldstatue")]
pub fn set_statue_state<W: StatueBounds>(world: &mut W, actor: ActorIndex, state: StatueState) {
    world.play_animation(actor, state as i32);
    let number = world.actors().get(actor).territory.kind_state();
    match StatueState::of(number) {
        Some(StatueState::Awake) => {
            world.enable_kit_model(actor, true);
            world.set_model_keeping_animation(actor, AWAKE_MODEL);
            let marker = marker_of(world, actor);
            let node = if world.game_flag(SUMMONED_BEFORE) {
                8
            } else {
                2
            };
            world.enter_node_camera(marker, node, PodFlags::HOLD_AT_END);
            world.send_to_actor_id(CUTSCENE_PROP, AWAKE_MESSAGE, 2);
            wrap_in_magic(world, actor);
            let position = world.actors().get(actor).position;
            world.lock_main_player_at(CONTROL_LOCK, &position);
        }
        Some(StatueState::SpellFirst) => world.set_game_flag_to(SUMMONED_BEFORE, true),
        Some(StatueState::HandOver) => {
            world.release_pod();
            unwrap_magic(world, actor);
            let main = world.main_player();
            let this = world.actors().get(actor);
            let (position, yaw) = (this.position, this.rotation.y);
            world.send_interrupt_at_with_value(
                main,
                InterruptId::SPLIT_OFF_GOLDEN_GOLIATH,
                &position,
                yaw,
            );
            world.clear_game_flag(SPELL_CAST);
            world.release_resources(actor);
            world
                .actors_mut()
                .get_mut(actor)
                .lifecycle
                .set_visible(false);
        }
        Some(StatueState::StandIn) => {
            if world.actors().get(actor).lifecycle.visible() {
                world.release_resources(actor);
                world
                    .actors_mut()
                    .get_mut(actor)
                    .lifecycle
                    .set_visible(false);
            }
        }
        Some(StatueState::Cutscene) => {
            world.set_model_keeping_animation(actor, AWAKE_MODEL);
        }
        Some(StatueState::Waiting | StatueState::SpellAgain) | None => {}
    }
}

/// K5. The first update: the kit's route, then the state the player's form asks for: the statue
/// stands in when the main player already is the Golden Goliath; else the spell's flag is cleared
/// and a cutscene may take the statue.
#[doc(alias = "func_808002C8_chgoldstatue")]
pub fn statue_first_update<W: StatueBounds>(world: &mut W, actor: ActorIndex) {
    world.route_at_position(actor);
    if world.main_player_transformation() == GOLDEN_GOLIATH_TRANSFORMATION {
        set_statue_state(world, actor, StatueState::StandIn);
        return;
    }
    world.clear_game_flag(SPELL_CAST);
    if world.cutscene_started() {
        set_statue_state(world, actor, StatueState::Cutscene);
    }
}

/// K6. A frame of the magic (a statue that was drawn this frame): the sphere and the two columns
/// of sparkles around the bone, the effect's own update; an awake statue whose effect has run its
/// time and faded in goes steady and on to the spell.
///
/// # Panics
///
/// If the statue was drawn and has no effect in block 1 (the original reads through NULL).
#[doc(alias = "func_8080032C_chgoldstatue")]
pub fn update_statue_magic<W: StatueBounds>(world: &mut W, actor: ActorIndex) {
    let zero = world.vector(StatueVector::Zero);
    let up = world.vector(StatueVector::Up);
    let mid = world.vector(StatueVector::Mid);
    let down = world.vector(StatueVector::Down);
    let has_effect = world.magic_effect_mut(actor, EFFECT_BLOCK).is_some();
    if !world.actors().get(actor).activity.drawn_this_frame() {
        return;
    }
    assert!(
        has_effect,
        "golden statue: no magic effect in block 1 (the original reads through NULL)"
    );
    let marker = marker_of(world, actor);
    let bone = world.bone_position(marker, MAGIC_BONE);
    let awake = StatueState::of(world.actors().get(actor).territory.kind_state())
        == Some(StatueState::Awake);
    let settled = with_magic_effect(world, actor, EFFECT_BLOCK, |world, effect| {
        update_magic_sphere(world, effect, 175.0, 0, 20, &mid, Some(&bone), Some(&zero));
        update_magic_column(
            world,
            effect,
            150.0,
            150.0,
            21,
            35,
            &down,
            Some(&bone),
            Some(&zero),
        );
        update_magic_column(
            world,
            effect,
            150.0,
            100.0,
            36,
            45,
            &up,
            Some(&bone),
            Some(&zero),
        );
        update_magic_effect(world, effect);
        let settled =
            awake && effect.time_left() == 0.0 && fade_in_magic_effect(world, effect, 2.0);
        if settled {
            effect.begin_steady(1.0);
        }
        settled
    });
    if settled {
        let next = if world.game_flag(SUMMONED_BEFORE) {
            StatueState::SpellAgain
        } else {
            StatueState::SpellFirst
        };
        set_statue_state(world, actor, next);
    }
}

/// Starts the effect's fade-out.
///
/// # Panics
///
/// If the statue has no effect in block 1 (the original reads through NULL).
fn begin_fade_out<W: StatueBounds>(world: &mut W, actor: ActorIndex, has_effect: bool, time: f32) {
    assert!(
        has_effect,
        "golden statue: no magic effect in block 1 (the original reads through NULL)"
    );
    with_magic_effect(world, actor, EFFECT_BLOCK, |_, effect| {
        effect.begin_fade_out(time);
    });
}

/// K7. The statue's update (an actor that is not being deleted): waiting pushes the player out of
/// its cylinder until the spell is cast; awake runs the magic; the spell's two forms play their
/// sounds at their times, start the fade-out and hand over; handing over waits for the player to
/// leave the territory; standing in tells the goliath, each frame the player is in it, that he is
/// at the statue. The loop sound plays while the animation is before 0.38 seconds in the spell.
///
/// # Panics
///
/// If a spell state finds no effect in block 1 where the original uses it.
#[doc(alias = "func_80800528_chgoldstatue")]
pub fn statue_update<W: StatueBounds>(world: &mut W, actor: ActorIndex) {
    if world.actors().get(actor).lifecycle.pending_delete() {
        return;
    }
    let mut play_loop = false;
    let has_effect = world.magic_effect_mut(actor, EFFECT_BLOCK).is_some();
    let number = world.actors().get(actor).territory.kind_state();
    match StatueState::of(number) {
        Some(StatueState::Waiting) => {
            let mut position = world.actors().get(actor).position;
            world.keep_out_of_cylinder(&mut position, 240.0, 0.0, 100.0, 14);
            world.actors_mut().get_mut(actor).position = position;
            if world.game_flag(SPELL_CAST) {
                set_statue_state(world, actor, StatueState::Awake);
            }
        }
        Some(StatueState::Awake) => update_statue_magic(world, actor),
        Some(StatueState::SpellFirst) => {
            if world.has_passed(actor, 0.35) {
                world.glowbo_appears();
            }
            if world.animation_timer(actor) < 0.38 {
                play_loop = true;
            }
            let position = world.actors().get(actor).position;
            if world.has_passed(actor, 0.38) {
                world.play_one_shot(actor, &position, StatueSound::ShotFirst);
            } else if world.first_passed(actor, StatueTimes::First) {
                world.play_one_shot(actor, &position, StatueSound::ShotSecond);
            } else if world.first_passed(actor, StatueTimes::Second) {
                world.play_one_shot(actor, &position, StatueSound::ShotThird);
            }
            if world.has_passed(actor, 0.39) {
                world.set_game_flag(SPELL_DONE);
                begin_fade_out(world, actor, has_effect, 3.0);
            }
            update_statue_magic(world, actor);
            if world.is_stopped(actor) {
                set_statue_state(world, actor, StatueState::HandOver);
            }
        }
        Some(StatueState::SpellAgain) => {
            update_statue_magic(world, actor);
            if world.animation_timer(actor) < 0.38 {
                play_loop = true;
            }
            let position = world.actors().get(actor).position;
            world.play_one_shot_from(actor, &position, StatueSound::ShotFirst, 0.38);
            if world.has_passed(actor, 0.34) {
                begin_fade_out(world, actor, has_effect, 0.25);
                world.set_game_flag(SPELL_DONE);
            } else if world.has_passed(actor, 0.39) {
                set_statue_state(world, actor, StatueState::HandOver);
            }
        }
        Some(StatueState::HandOver) => {
            if !world.player_in_territory(actor) {
                set_statue_state(world, actor, StatueState::StandIn);
            }
        }
        Some(StatueState::StandIn) => {
            if world.player_in_territory(actor) {
                let main = world.main_player();
                world.send_interrupt(main, InterruptId::GOLIATH_AT_STATUE);
            }
        }
        Some(StatueState::Cutscene) | None => {}
    }
    if play_loop {
        play_loop_sound(world, actor);
    }
}

/// The loop sound of the spell: the actor's loop is kept going, and the second description's
/// source is kept in the low nine bits of the word at +0x6C.
fn play_loop_sound<W: StatueBounds>(world: &mut W, actor: ActorIndex) {
    let this = world.actors().get(actor);
    let (position, ids, positional) = (
        this.position,
        this.ids.0,
        this.territory.sounds_are_positional(),
    );
    world.update_loop_sound(actor, &position, true, StatueSound::LoopFirst);
    let source = match (ids & 0xFF) as u8 {
        0 => None,
        byte => Some(SourceId(byte)),
    };
    let source = world.update_source(source, &position, true, StatueSound::LoopSecond, positional);
    let bits = u32::from(source.map_or(0, |source| source.0));
    let this = world.actors_mut().get_mut(actor);
    this.ids.0 = (this.ids.0 & !LOOP_SOURCE_BITS) | (bits & LOOP_SOURCE_BITS);
}

#[cfg(test)]
#[path = "test_world_statue.rs"]
pub(crate) mod test_world;

#[cfg(test)]
#[path = "statue_tests.rs"]
mod tests;
