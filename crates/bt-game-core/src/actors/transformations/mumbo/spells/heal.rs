//! `actors::transformations::mumbo::spells::heal` (TU `ch/mumbo/healspell.c`, overlay
//! `chmumbohealspell`): the actor of Mumbo's heal spell (actor id 0x4D8), which cures the sick
//! dinosaur with L5's magic effect.
//!
//! The actor is a small state machine on the territory's kind state ([`HealPhase`]). Mumbo's pad
//! asks for the cast (message 0x4B); the sparkles gather in a column over the pad (phases 3 to 6)
//! and are freed; the cutscene then sends the beam message (0x49 with 0x71), the sparkles
//! surround the sick dinosaur (phases 9 and 10), and the last phase sets the flags that say the
//! child is healed. A cancel (0xB with the pad's 0x10) releases the pod camera and deletes the
//! actor (phase 7).
//!
//! Provenance (R-6.2):
//! * The actor's data block 0 holds the [`MagicEffect`]; the world keeps it
//!   ([`MagicBlocks`]) and every
//!   call of L5's functions runs on the effect taken out beside the world (`with_effect`, the
//!   5-0 §3.6 exception to R-local). L5's functions are the methods of [`HealEffects`], one each.
//! * `D_808008D0_chmumbohealspell` (0xC bytes) is the beam's tint ([`HealTint`]) and
//!   `D_808008DC`, `D_808008E8` and `D_808008F4` (0xC bytes each) the gathering column's three
//!   vectors ([`HealColumn`]); all four are ROM content, read at run time through
//!   [`HealServices`]. The descriptor `D_80800900_chmumbohealspell` (0x50 bytes) is made by
//!   [`heal_info`].
//! * The phase is the kind state, which the original stores by playing the animation of that
//!   number (`func_80102424`): [`set_heal_phase`] ends with that call and the world's answer
//!   stores it.
//!
//! Equivalence decisions:
//! * The K&R phase setter `func_80800450_chmumbohealspell` and its caller order are kept: every
//!   phase's calls in the original's order, the animation last, also for a number that no phase
//!   handles.
//! * Phase 10 asks for the dinosaur and uses it without a test (a glitch candidate, Q-4dT2-10):
//!   "heal spell: no sick dinosaur".

use crate::actors::framework::animation::playback::AnimationIndex;
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::kind::{ActorId, ActorInfo};
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::messages::Message;
use crate::actors::framework::world::ActorWorld;
use crate::subsystems::effects::mumbo_magic::effect::{MagicBlocks, MagicEffect, TintStrength};
use crate::subsystems::progress::GameFlag;
use crate::world::manager::MapId;
use crate::world::scene::DrawLayer;
use bt_core::math::color::IntRgb;
use bt_core::math::vec3::Vec3;
use bt_render::gfx::display_list::DisplayList;

/// N2. The heal spell's actor id (the registry's).
pub const HEAL_SPELL_ACTOR: ActorId = ActorId(0x4D8);
/// N2. The sick dinosaur's actor id.
pub const SICK_DINOSAUR: ActorId = ActorId(0x52D);
/// N2. The pad of Mumbo's spell the sparkles' sprite comes from.
pub const HEAL_PAD: i32 = 0x10;

impl GameFlag {
    /// N3. Set while the cast has been asked for and not yet finished (`0x9DE`).
    pub const HEAL_SPELL_ASKED: GameFlag = GameFlag(0x9DE);
    /// N3. Set when the cast is done (`0x9DF`).
    pub const HEAL_SPELL_DONE: GameFlag = GameFlag(0x9DF);
    /// N3. Set when the child is healed (`0x15E`).
    pub const CHILD_HEALED: GameFlag = GameFlag(0x15E);
    /// N3. Set when Mumbo has learnt the spell (`0x189`).
    pub const HEAL_SPELL_LEARNT: GameFlag = GameFlag(0x189);
}

/// The map in which a healed child stops the spell from starting (the dinosaurs' island).
const CHILD_MAP: MapId = MapId(0x155);

/// T5. The heal actor's phase, the territory's kind state (O2): 1 to 11; the update does
/// something for 2 to 7, 9 and 10.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HealPhase(pub u8);

impl HealPhase {
    /// The actor waits for the pad to ask.
    pub const WAITING: HealPhase = HealPhase(1);
    /// The pad has asked: the actor is active and waits for the cast flag.
    pub const CAST_ASKED: HealPhase = HealPhase(2);
    /// The sparkles gather and fade in.
    pub const GATHER: HealPhase = HealPhase(3);
    /// The sparkles are held at their place.
    pub const HOLD: HealPhase = HealPhase(4);
    /// The sparkles stay at their size.
    pub const STEADY: HealPhase = HealPhase(5);
    /// The sparkles fade out.
    pub const FADE_OUT: HealPhase = HealPhase(6);
    /// The spell is cancelled: the cutscene starts, then the actor deletes itself.
    pub const CANCELLED: HealPhase = HealPhase(7);
    /// The gathering's effect is freed.
    pub const RELEASE: HealPhase = HealPhase(8);
    /// The beam: the sparkles surround the sick dinosaur.
    pub const BEAM: HealPhase = HealPhase(9);
    /// The beam fades out.
    pub const BEAM_FADE: HealPhase = HealPhase(10);
    /// The child is healed: the flags are set.
    pub const HEALED: HealPhase = HealPhase(11);
}

/// T7. The beam's tint colour (`D_808008D0_chmumbohealspell`, 0xC bytes, ROM content).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HealTint(pub IntRgb);

/// T6. The gathering column's three vectors (`D_808008E8`, `D_808008F4` and `D_808008DC` of
/// `chmumbohealspell`, 0xC bytes each, ROM content).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HealColumn {
    /// `D_808008E8`: the column's centre.
    pub centre: Vec3,
    /// `D_808008F4`: the sparkles' offset.
    pub offset: Vec3,
    /// `D_808008DC`: the sparkles' rotation.
    pub rotation: Vec3,
}

/// The block of the actor's data that holds the effect.
const EFFECT_BLOCK: u32 = 0;
/// The sparkles of the effect.
const SPARKLES: i32 = 0x3C;
/// The tint strength both casts use.
const TINT_STRENGTH: TintStrength = TintStrength(0x7D);
/// The effect's scale.
const EFFECT_SCALE: f32 = 0.65;
/// The seconds of the gathering's fade-in and its steady and fade-out modes.
const MODE_SECONDS: f32 = 3.0;
/// The seconds the sparkles are held (phase 4).
const HOLD_SECONDS: f32 = 4.0;
/// The offset the sparkles are scattered to in the beam's start.
const BEAM_OFFSET: f32 = 375.0;
/// The column's height and radius, and the sparkles' range (phases 3 to 6).
const COLUMN_HEIGHT: f32 = 1400.0;
const COLUMN_RADIUS: f32 = 500.0;
const SPARKLE_RANGE: (i32, i32) = (0, 60);
/// The cutscene of the cancel and its argument.
const CANCEL_CUTSCENE: (i32, i32) = (0x121, 0x71);
/// The message the sick dinosaur is sent when the beam fades, and its argument.
const DINOSAUR_MESSAGE: (Message, i32) = (Message(0x33), 0);
/// The draw layer of the gathering.
const GATHER_LAYER: DrawLayer = DrawLayer(2);
/// The cameras of the gathering and of the beam: the node and the flags.
const GATHER_CAMERA: (i32, i32) = (HEAL_PAD, 0x800);
const BEAM_CAMERA: (i32, i32) = (0, 0x2900);

/// The messages the actor handles.
const ASK_TO_CAST: Message = Message(0x4B);
/// The message argument of the pad's cancel and of the beam.
const CANCEL_ARGUMENT: i32 = HEAL_PAD;
const BEAM_ARGUMENT: i32 = 0x71;
/// What the message hook answers.
const ANSWER_HANDLED: i32 = 1;
const ANSWER_CANCELLED: i32 = 4;
const ANSWER_NOT_HANDLED: i32 = 0;
const ANSWER_OTHER_CANCEL: i32 = 3;

/// L5's functions (`_sumumbofx_entrypoint_N`) as the heal spell calls them: one method each, the
/// effect handed to it (taken out beside the world by `with_effect`).
pub trait HealEffects: Sized {
    /// `_sumumbofx_entrypoint_0`. Makes an effect of `count` sparkles in a block of the actor.
    fn create_magic_effect(&mut self, actor: ActorIndex, block: u32, count: i32, sprite: i16);
    /// `_sumumbofx_entrypoint_1`. Frees the effect of a block.
    fn free_magic_effect(&mut self, actor: ActorIndex, block: u32);
    /// `_sumumbofx_entrypoint_2`. Resets the effect.
    fn reset_magic_effect(&mut self, effect: &mut MagicEffect);
    /// `_sumumbofx_entrypoint_3`. Scatters the sparkles at random within an offset.
    fn randomise_magic_effect(&mut self, effect: &mut MagicEffect, max_offset: f32);
    /// `_sumumbofx_entrypoint_4`. Fills the effect.
    fn fill_magic_effect(&mut self, effect: &mut MagicEffect);
    /// `_sumumbofx_entrypoint_5`. Fades the sparkles in over a time.
    fn fade_in_magic_effect(&mut self, effect: &mut MagicEffect, spawn_time: f32) -> bool;
    /// `_sumumbofx_entrypoint_6`. Moves the sparkles in a column.
    #[allow(clippy::too_many_arguments)] // the original's call: the owner packs the arguments in its unit
    fn update_magic_column(
        &mut self,
        effect: &mut MagicEffect,
        max_height: f32,
        radius: f32,
        first: i32,
        last: i32,
        centre: &Vec3,
        offset: Option<&Vec3>,
        rotation: Option<&Vec3>,
    );
    /// `_sumumbofx_entrypoint_7`. Moves the sparkles on a sphere.
    #[allow(clippy::too_many_arguments)] // the original's call: the owner packs the arguments in its unit
    fn update_magic_sphere(
        &mut self,
        effect: &mut MagicEffect,
        radius: f32,
        first: i32,
        last: i32,
        centre: &Vec3,
        offset: Option<&Vec3>,
        rotation: Option<&Vec3>,
    );
    /// `_sumumbofx_entrypoint_8`. Draws the sparkles.
    fn draw_magic_effect(&mut self, effect: &mut MagicEffect, gfx: &mut DisplayList);
    /// `_sumumbofx_entrypoint_9`. Applies the screen tint into the display list.
    fn apply_magic_tint(&mut self, effect: &mut MagicEffect, gfx: &mut DisplayList);
    /// `_sumumbofx_entrypoint_14`. A frame of the effect.
    fn update_magic_effect(&mut self, effect: &mut MagicEffect);
    /// `_sumumbofx_entrypoint_15`. Starts the fade-in mode for a duration.
    fn begin_magic_fade_in(&mut self, effect: &mut MagicEffect, duration: f32);
    /// `_sumumbofx_entrypoint_16`. Starts the fade-out mode.
    fn begin_magic_fade_out(&mut self, effect: &mut MagicEffect, duration: f32);
    /// `_sumumbofx_entrypoint_17`. Starts the steady mode.
    fn begin_magic_steady(&mut self, effect: &mut MagicEffect, duration: f32);
    /// `_sumumbofx_entrypoint_18`. Starts the held mode.
    fn begin_magic_held(&mut self, effect: &mut MagicEffect, duration: f32);
    /// `_sumumbofx_entrypoint_21`. The seconds the effect's mode has left.
    fn magic_time_left(&mut self, effect: &mut MagicEffect) -> f32;
    /// `_sumumbofx_entrypoint_24`. Sets the effect's scale.
    fn set_magic_scale(&mut self, effect: &mut MagicEffect, scale: f32);
    /// `_sumumbofx_entrypoint_25`. Sets the effect's screen tint.
    fn set_magic_tint(&mut self, effect: &mut MagicEffect, strength: TintStrength, colour: &IntRgb);
}

/// What the heal spell asks of the rest of the game besides L5's effect: one call of the
/// original each (the original's callee in the method's doc).
pub trait HealServices: Sized {
    /// `func_800DA298`. Whether a game flag is set.
    fn game_flag(&mut self, flag: GameFlag) -> bool;
    /// `func_800DA544`. Sets a game flag.
    fn set_game_flag(&mut self, flag: GameFlag);
    /// `func_800DA524`. Clears a game flag.
    fn clear_game_flag(&mut self, flag: GameFlag);
    /// `func_800EA05C`. The current map.
    fn current_map(&mut self) -> MapId;
    /// `func_800FFA88`. Marks the actor of a marker for deletion.
    fn delete_heal_marker(&mut self, marker: MarkerId);
    /// `func_80103110`. Makes the actor active or inactive.
    fn set_heal_active(&mut self, actor: ActorIndex, active: bool);
    /// `func_80102424`. Plays the animation of a number, which stores it as the actor's kind
    /// state.
    fn play_heal_animation(&mut self, actor: ActorIndex, index: AnimationIndex);
    /// `func_8010A800`. Sets the actor's draw layer.
    fn set_heal_draw_layer(&mut self, actor: ActorIndex, layer: DrawLayer);
    /// `_chmumbopad_entrypoint_0`. The sprite the pad's spell uses (R-up, Q-4dT2-8).
    fn spell_target(&mut self, pad: i32) -> i32;
    /// `_chglowbo_entrypoint_6`. Queues the glowbo's reward (R-up, Q-4dT2-8).
    fn queue_glowbo_reward(&mut self);
    /// `_capod_entrypoint_13`. Starts the camera of a pod node.
    fn start_node_camera(&mut self, owner: MarkerId, target: MarkerId, node: i32, flags: i32);
    /// `_capod_entrypoint_14`. Releases the pod camera.
    fn release_pod_camera(&mut self);
    /// `_glcutDll_entrypoint_6`. Starts a cutscene.
    fn start_cutscene(&mut self, cutscene: i32, argument: i32);
    /// `_subaddiefind_entrypoint_2`. The first actor of an id.
    fn find_actor(&mut self, id: ActorId) -> Option<ActorIndex>;
    /// `func_80103EAC`. The radius of the actor's model at its scale.
    fn scaled_radius(&mut self, actor: ActorIndex) -> f32;
    /// `func_80101180`. Sends a message to the first actor of an id.
    fn send_to_actor_id(&mut self, id: ActorId, message: Message, argument: i32);
    /// `D_808008D0_chmumbohealspell` (ROM): the beam's tint.
    fn heal_tint(&mut self) -> HealTint;
    /// `D_808008DC`, `D_808008E8` and `D_808008F4` (ROM): the gathering column's vectors.
    fn heal_column(&mut self) -> HealColumn;
}

/// The worlds the heal spell needs.
pub trait HealBounds: ActorWorld + MagicBlocks + HealEffects + HealServices {}

impl<W> HealBounds for W where W: ActorWorld + MagicBlocks + HealEffects + HealServices {}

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
        .expect("heal spell: the actor has no marker")
}

/// Runs `f` on the actor's effect (`func_80100094(actor, 0)`): the effect is taken out of its
/// block for the call and put back (the 5-0 §3.6 exception to R-local).
///
/// # Panics
///
/// If the actor has no effect in its block (the original hands NULL to L5's function).
fn with_effect<W: HealBounds, R>(
    world: &mut W,
    actor: ActorIndex,
    f: impl FnOnce(&mut W, &mut MagicEffect) -> R,
) -> R {
    let mut effect = world.detach_magic_effect(actor, EFFECT_BLOCK);
    let result = f(world, &mut effect);
    world.attach_magic_effect(actor, EFFECT_BLOCK, effect);
    result
}

/// The actor's phase.
fn phase_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> HealPhase {
    HealPhase(world.actors().get(actor).territory.kind_state() as u8)
}

/// F12. The actor's first update (`func_80800000_chmumbohealspell`): the actor deletes itself
/// when the child is healed and the map is the child's, or when the spell is not learnt; then it
/// is inactive until the pad asks.
#[doc(alias = "func_80800000_chmumbohealspell")]
pub fn heal_first_update<W: HealBounds>(world: &mut W, actor: ActorIndex) {
    let healed_here = world.game_flag(GameFlag::CHILD_HEALED) && world.current_map() == CHILD_MAP;
    if healed_here || !world.game_flag(GameFlag::HEAL_SPELL_LEARNT) {
        let marker = marker_of(world, actor);
        world.delete_heal_marker(marker);
    }
    world.set_heal_active(actor, false);
}

/// F13. Moves the gathering column (`func_80800740_chmumbohealspell`): the column's vectors are
/// read from the ROM each time.
#[doc(alias = "func_80800740_chmumbohealspell")]
pub fn move_gathering_column<W: HealBounds>(world: &mut W, actor: ActorIndex) {
    let column = world.heal_column();
    with_effect(world, actor, |world, effect| {
        world.update_magic_column(
            effect,
            COLUMN_HEIGHT,
            COLUMN_RADIUS,
            SPARKLE_RANGE.0,
            SPARKLE_RANGE.1,
            &column.centre,
            Some(&column.offset),
            Some(&column.rotation),
        );
    });
}

/// A frame of the effect and whether its mode is over (the seconds left are 0 or less).
fn update_and_test<W: HealBounds>(world: &mut W, actor: ActorIndex) -> bool {
    with_effect(world, actor, |world, effect| {
        world.update_magic_effect(effect)
    });
    with_effect(world, actor, |world, effect| world.magic_time_left(effect)) <= 0.0
}

/// Moves the sparkles over the sick dinosaur (the effect is fetched before the radius is asked,
/// as in the original's argument list).
fn surround_dinosaur<W: HealBounds>(world: &mut W, actor: ActorIndex, dinosaur: ActorIndex) {
    let centre = world.actors().get(dinosaur).position;
    with_effect(world, actor, |world, effect| {
        let radius = world.scaled_radius(dinosaur);
        world.update_magic_sphere(
            effect,
            radius,
            SPARKLE_RANGE.0,
            SPARKLE_RANGE.1,
            &centre,
            None,
            None,
        );
    });
}

/// F12. A frame of the actor (`func_80800074_chmumbohealspell`): the phases 3 to 6 move the
/// column, step the effect and go on when its mode is over; 2 waits for the cast flag; 7
/// deletes the actor; 9 and 10 put the sparkles around the sick dinosaur.
///
/// # Panics
///
/// "heal spell: no sick dinosaur" in phase 10 without the dinosaur (the original reads its
/// position through NULL; a glitch candidate, Q-4dT2-10), and as `with_effect`.
#[doc(alias = "func_80800074_chmumbohealspell")]
pub fn heal_update<W: HealBounds>(world: &mut W, actor: ActorIndex) {
    match phase_of(world, actor) {
        HealPhase::CAST_ASKED => {
            if world.game_flag(GameFlag::HEAL_SPELL_ASKED) {
                set_heal_phase(world, actor, HealPhase::GATHER);
            }
        }
        HealPhase::GATHER => {
            move_gathering_column(world, actor);
            if update_and_test(world, actor) {
                set_heal_phase(world, actor, HealPhase::HOLD);
            }
        }
        HealPhase::HOLD => {
            move_gathering_column(world, actor);
            with_effect(world, actor, |world, effect| {
                world.update_magic_effect(effect)
            });
            with_effect(world, actor, |world, effect| {
                world.fade_in_magic_effect(effect, HOLD_SECONDS);
            });
            if with_effect(world, actor, |world, effect| world.magic_time_left(effect)) <= 0.0 {
                set_heal_phase(world, actor, HealPhase::STEADY);
            }
        }
        HealPhase::STEADY => {
            move_gathering_column(world, actor);
            if update_and_test(world, actor) {
                set_heal_phase(world, actor, HealPhase::FADE_OUT);
            }
        }
        HealPhase::FADE_OUT => {
            move_gathering_column(world, actor);
            if update_and_test(world, actor) {
                set_heal_phase(world, actor, HealPhase::RELEASE);
            }
        }
        HealPhase::CANCELLED => {
            let marker = marker_of(world, actor);
            world.delete_heal_marker(marker);
        }
        HealPhase::BEAM => {
            if let Some(dinosaur) = world.find_actor(SICK_DINOSAUR) {
                surround_dinosaur(world, actor, dinosaur);
            }
            if update_and_test(world, actor) {
                set_heal_phase(world, actor, HealPhase::BEAM_FADE);
            }
        }
        HealPhase::BEAM_FADE => {
            let dinosaur = world
                .find_actor(SICK_DINOSAUR)
                .expect("heal spell: no sick dinosaur");
            surround_dinosaur(world, actor, dinosaur);
            if update_and_test(world, actor) {
                set_heal_phase(world, actor, HealPhase::HEALED);
            }
        }
        _ => {}
    }
}

/// F12. The actor's messages (`func_808003A8_chmumbohealspell`): 0x4B asks for the cast (the
/// actor is active, the answer 1); 0xB with the pad's 0x10 releases the pod camera and cancels
/// (4), with another argument it answers 3; 0x49 with 0x71 starts the beam (1); every other
/// message is not handled (0).
#[doc(alias = "func_808003A8_chmumbohealspell")]
pub fn heal_on_message<W: HealBounds>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        ASK_TO_CAST => {
            set_heal_phase(world, actor, HealPhase::CAST_ASKED);
            world.set_heal_active(actor, true);
            ANSWER_HANDLED
        }
        Message::SHOT_END => {
            if argument == CANCEL_ARGUMENT {
                world.release_pod_camera();
                set_heal_phase(world, actor, HealPhase::CANCELLED);
                ANSWER_CANCELLED
            } else {
                ANSWER_OTHER_CANCEL
            }
        }
        Message::MAP_LOADED => {
            if argument == BEAM_ARGUMENT {
                set_heal_phase(world, actor, HealPhase::BEAM);
                ANSWER_HANDLED
            } else {
                ANSWER_NOT_HANDLED
            }
        }
        _ => ANSWER_NOT_HANDLED,
    }
}

/// Makes the effect of a cast: the spell's sprite from the pad, then the effect reset, tinted
/// with `tint` and scaled.
fn make_cast_effect<W: HealBounds>(world: &mut W, actor: ActorIndex, tint: &IntRgb) {
    let sprite = world.spell_target(HEAL_PAD) as i16;
    world.create_magic_effect(actor, EFFECT_BLOCK, SPARKLES, sprite);
    with_effect(world, actor, |world, effect| {
        world.reset_magic_effect(effect)
    });
    with_effect(world, actor, |world, effect| {
        world.set_magic_tint(effect, TINT_STRENGTH, tint);
    });
    with_effect(world, actor, |world, effect| {
        world.set_magic_scale(effect, EFFECT_SCALE);
    });
}

/// F13. Switches the actor to a phase (`func_80800450_chmumbohealspell`, K&R: the actor comes from
/// the caller): each phase's calls in the original's order, then the animation of the phase's
/// number, which stores it as the kind state. A number no phase handles only plays the animation.
#[doc(alias = "func_80800450_chmumbohealspell")]
pub fn set_heal_phase<W: HealBounds>(world: &mut W, actor: ActorIndex, phase: HealPhase) {
    match phase {
        HealPhase::CAST_ASKED => world.set_heal_active(actor, true),
        HealPhase::GATHER => {
            make_cast_effect(world, actor, &IntRgb::default());
            with_effect(world, actor, |world, effect| {
                world.begin_magic_fade_in(effect, MODE_SECONDS);
            });
            let marker = marker_of(world, actor);
            world.start_node_camera(marker, marker, GATHER_CAMERA.0, GATHER_CAMERA.1);
            world.set_heal_draw_layer(actor, GATHER_LAYER);
        }
        HealPhase::HOLD => {
            with_effect(world, actor, |world, effect| {
                world.begin_magic_held(effect, HOLD_SECONDS);
            });
            world.queue_glowbo_reward();
        }
        HealPhase::STEADY => with_effect(world, actor, |world, effect| {
            world.begin_magic_steady(effect, MODE_SECONDS);
        }),
        HealPhase::FADE_OUT => with_effect(world, actor, |world, effect| {
            world.begin_magic_fade_out(effect, MODE_SECONDS);
        }),
        HealPhase::CANCELLED => world.start_cutscene(CANCEL_CUTSCENE.0, CANCEL_CUTSCENE.1),
        HealPhase::RELEASE => world.free_magic_effect(actor, EFFECT_BLOCK),
        HealPhase::BEAM => {
            world.set_heal_active(actor, true);
            let tint = world.heal_tint();
            make_cast_effect(world, actor, &tint.0);
            with_effect(world, actor, |world, effect| {
                world.begin_magic_steady(effect, MODE_SECONDS);
            });
            with_effect(world, actor, |world, effect| {
                world.randomise_magic_effect(effect, BEAM_OFFSET);
            });
            with_effect(world, actor, |world, effect| {
                world.fill_magic_effect(effect)
            });
            let marker = marker_of(world, actor);
            world.start_node_camera(marker, marker, BEAM_CAMERA.0, BEAM_CAMERA.1);
        }
        HealPhase::BEAM_FADE => {
            with_effect(world, actor, |world, effect| {
                world.begin_magic_fade_out(effect, MODE_SECONDS);
            });
            world.send_to_actor_id(SICK_DINOSAUR, DINOSAUR_MESSAGE.0, DINOSAUR_MESSAGE.1);
        }
        HealPhase::HEALED => {
            world.free_magic_effect(actor, EFFECT_BLOCK);
            world.clear_game_flag(GameFlag::HEAL_SPELL_ASKED);
            world.set_game_flag(GameFlag::HEAL_SPELL_DONE);
            world.set_game_flag(GameFlag::CHILD_HEALED);
        }
        _ => {}
    }
    world.play_heal_animation(actor, AnimationIndex(u32::from(phase.0)));
}

/// F12. Draws the actor (`func_80800800_chmumbohealspell`): with an effect, the tint of the
/// screen and then the sparkles, both into the display list the draw is given.
#[doc(alias = "func_80800800_chmumbohealspell")]
pub fn heal_draw<W: HealBounds>(world: &mut W, actor: ActorIndex, gfx: &mut DisplayList) {
    if world.magic_effect_mut(actor, EFFECT_BLOCK).is_none() {
        return;
    }
    with_effect(world, actor, |world, effect| {
        world.apply_magic_tint(effect, gfx)
    });
    with_effect(world, actor, |world, effect| {
        world.draw_magic_effect(effect, gfx)
    });
}

/// F14. The spell's kind (`D_80800900_chmumbohealspell`): its actor id and the hooks the code
/// names; the rest of the descriptor is the content's (the loader fills it).
#[doc(alias = "D_80800900_chmumbohealspell")]
pub fn heal_info<W: HealBounds>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: HEAL_SPELL_ACTOR,
        update: Some(heal_update::<W>),
        draw: Some(heal_draw::<W>),
        first_update: Some(heal_first_update::<W>),
        on_message: Some(heal_on_message::<W>),
        ..ActorInfo::default()
    }
}

/// F14. The getter of the spell's descriptor (`chmumbohealspell_entrypoint_0`).
#[doc(alias = "chmumbohealspell_entrypoint_0")]
pub fn heal_spell_entry<W: HealBounds>() -> ActorInfo<W> {
    heal_info()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::framework::array::{Actor, Actors};
    use crate::actors::framework::world::Framework;

    /// The world of a test: the spell (actor 0) and the dinosaur (actor 1, if present), the
    /// effect's block, the flags, and what the services were asked, in order.
    struct HealWorld {
        framework: Framework,
        effect: Option<MagicEffect>,
        flags: Vec<u16>,
        map: u16,
        dinosaur: bool,
        time_left: f32,
        calls: Vec<String>,
    }

    impl HealWorld {
        fn new(phase: u8) -> Self {
            let mut spell = Actor {
                marker: Some(MarkerId(3)),
                ..Actor::default()
            };
            spell.territory.set_kind_state(u32::from(phase));
            let dinosaur = Actor {
                position: Vec3::new(1.0, 2.0, 3.0),
                ..Actor::default()
            };
            HealWorld {
                framework: Framework {
                    actors: Actors::from_actors(vec![spell, dinosaur]),
                    ..Framework::default()
                },
                effect: Some(MagicEffect::default()),
                flags: Vec::new(),
                map: 0,
                dinosaur: true,
                time_left: 1.0,
                calls: Vec::new(),
            }
        }

        fn log(&mut self, call: impl Into<String>) {
            self.calls.push(call.into());
        }
    }

    impl ActorWorld for HealWorld {
        fn framework(&self) -> &Framework {
            &self.framework
        }
        fn framework_mut(&mut self) -> &mut Framework {
            &mut self.framework
        }
        fn kind_info(&mut self, _: crate::actors::framework::kind::KindRef) -> &ActorInfo<Self> {
            unreachable!()
        }
        fn kind_of(&mut self, _: ActorId) -> Option<crate::actors::framework::kind::KindRef> {
            unreachable!()
        }
    }

    impl MagicBlocks for HealWorld {
        fn allocate_magic_block(&mut self, _: ActorIndex, _: u32, _: usize) {
            unreachable!()
        }
        fn free_magic_block(&mut self, _: ActorIndex, _: u32) {
            unreachable!()
        }
        fn magic_effect_mut(&mut self, _: ActorIndex, _: u32) -> Option<&mut MagicEffect> {
            self.calls.push("block".to_string());
            self.effect.as_mut()
        }
        fn detach_magic_effect(&mut self, _: ActorIndex, _: u32) -> MagicEffect {
            self.calls.push("block".to_string());
            self.effect
                .take()
                .expect("heal spell: the actor has no effect block")
        }
        fn attach_magic_effect(&mut self, _: ActorIndex, _: u32, effect: MagicEffect) {
            self.effect = Some(effect);
        }
    }

    impl HealEffects for HealWorld {
        fn create_magic_effect(&mut self, _: ActorIndex, block: u32, count: i32, sprite: i16) {
            self.log(format!("create {block} {count} {sprite}"));
        }
        fn free_magic_effect(&mut self, _: ActorIndex, block: u32) {
            self.log(format!("free {block}"));
        }
        fn reset_magic_effect(&mut self, _: &mut MagicEffect) {
            self.log("reset");
        }
        fn randomise_magic_effect(&mut self, _: &mut MagicEffect, max_offset: f32) {
            self.log(format!("randomise {max_offset}"));
        }
        fn fill_magic_effect(&mut self, _: &mut MagicEffect) {
            self.log("fill");
        }
        fn fade_in_magic_effect(&mut self, _: &mut MagicEffect, spawn_time: f32) -> bool {
            self.log(format!("fade_in {spawn_time}"));
            false
        }
        fn update_magic_column(
            &mut self,
            _: &mut MagicEffect,
            max_height: f32,
            radius: f32,
            first: i32,
            last: i32,
            centre: &Vec3,
            offset: Option<&Vec3>,
            rotation: Option<&Vec3>,
        ) {
            self.log(format!(
                "column {max_height} {radius} {first} {last} {} {} {}",
                centre.x,
                offset.map_or(-1.0, |v| v.x),
                rotation.map_or(-1.0, |v| v.x)
            ));
        }
        fn update_magic_sphere(
            &mut self,
            _: &mut MagicEffect,
            radius: f32,
            first: i32,
            last: i32,
            centre: &Vec3,
            offset: Option<&Vec3>,
            rotation: Option<&Vec3>,
        ) {
            self.log(format!(
                "sphere {radius} {first} {last} {} {} {}",
                centre.z,
                offset.is_some(),
                rotation.is_some()
            ));
        }
        fn draw_magic_effect(&mut self, _: &mut MagicEffect, _: &mut DisplayList) {
            self.log("draw");
        }
        fn apply_magic_tint(&mut self, _: &mut MagicEffect, _: &mut DisplayList) {
            self.log("screen_tint");
        }
        fn update_magic_effect(&mut self, _: &mut MagicEffect) {
            self.log("update");
        }
        fn begin_magic_fade_in(&mut self, _: &mut MagicEffect, duration: f32) {
            self.log(format!("begin_fade_in {duration}"));
        }
        fn begin_magic_fade_out(&mut self, _: &mut MagicEffect, duration: f32) {
            self.log(format!("begin_fade_out {duration}"));
        }
        fn begin_magic_steady(&mut self, _: &mut MagicEffect, duration: f32) {
            self.log(format!("begin_steady {duration}"));
        }
        fn begin_magic_held(&mut self, _: &mut MagicEffect, duration: f32) {
            self.log(format!("begin_held {duration}"));
        }
        fn magic_time_left(&mut self, _: &mut MagicEffect) -> f32 {
            self.log("time_left");
            self.time_left
        }
        fn set_magic_scale(&mut self, _: &mut MagicEffect, scale: f32) {
            self.log(format!("scale {scale}"));
        }
        fn set_magic_tint(&mut self, _: &mut MagicEffect, strength: TintStrength, colour: &IntRgb) {
            self.log(format!("tint {} {}", strength.0, colour.g));
        }
    }

    impl HealServices for HealWorld {
        fn game_flag(&mut self, flag: GameFlag) -> bool {
            self.log(format!("flag {:#X}", flag.0));
            self.flags.contains(&flag.0)
        }
        fn set_game_flag(&mut self, flag: GameFlag) {
            self.log(format!("set {:#X}", flag.0));
        }
        fn clear_game_flag(&mut self, flag: GameFlag) {
            self.log(format!("clear {:#X}", flag.0));
        }
        fn current_map(&mut self) -> MapId {
            self.log("map");
            MapId(self.map)
        }
        fn delete_heal_marker(&mut self, marker: MarkerId) {
            self.log(format!("delete {}", marker.0));
        }
        fn set_heal_active(&mut self, _: ActorIndex, active: bool) {
            self.log(format!("active {active}"));
        }
        fn play_heal_animation(&mut self, actor: ActorIndex, index: AnimationIndex) {
            self.log(format!("animation {}", index.0));
            self.framework
                .actors
                .get_mut(actor)
                .territory
                .set_kind_state(index.0);
        }
        fn set_heal_draw_layer(&mut self, _: ActorIndex, layer: DrawLayer) {
            self.log(format!("layer {}", layer.0));
        }
        fn spell_target(&mut self, pad: i32) -> i32 {
            self.log(format!("pad {pad}"));
            0x1234
        }
        fn queue_glowbo_reward(&mut self) {
            self.log("glowbo");
        }
        fn start_node_camera(&mut self, owner: MarkerId, target: MarkerId, node: i32, flags: i32) {
            self.log(format!("camera {} {} {node} {flags:#X}", owner.0, target.0));
        }
        fn release_pod_camera(&mut self) {
            self.log("release_camera");
        }
        fn start_cutscene(&mut self, cutscene: i32, argument: i32) {
            self.log(format!("cutscene {cutscene:#X} {argument:#X}"));
        }
        fn find_actor(&mut self, id: ActorId) -> Option<ActorIndex> {
            self.log(format!("find {:#X}", id.0));
            self.dinosaur.then_some(ActorIndex(1))
        }
        fn scaled_radius(&mut self, _: ActorIndex) -> f32 {
            self.log("radius");
            90.0
        }
        fn send_to_actor_id(&mut self, id: ActorId, message: Message, argument: i32) {
            self.log(format!("send {:#X} {:#X} {argument}", id.0, message.0));
        }
        fn heal_tint(&mut self) -> HealTint {
            HealTint(IntRgb { r: 1, g: 2, b: 3 })
        }
        fn heal_column(&mut self) -> HealColumn {
            HealColumn {
                centre: Vec3::new(10.0, 0.0, 0.0),
                offset: Vec3::new(20.0, 0.0, 0.0),
                rotation: Vec3::new(30.0, 0.0, 0.0),
            }
        }
    }

    const ACTOR: ActorIndex = ActorIndex(0);

    fn phase(world: &HealWorld) -> u8 {
        world.framework.actors.get(ACTOR).territory.kind_state() as u8
    }

    #[test]
    fn the_first_update_deletes_the_spell_when_it_is_not_learnt_or_the_child_is_healed_there() {
        let mut world = HealWorld::new(0);
        heal_first_update(&mut world, ACTOR);
        assert_eq!(
            world.calls,
            ["flag 0x15E", "flag 0x189", "delete 3", "active false"]
        );
        let mut world = HealWorld::new(0);
        world.flags = vec![0x189];
        heal_first_update(&mut world, ACTOR);
        assert_eq!(world.calls, ["flag 0x15E", "flag 0x189", "active false"]);
        // Healed, but in another map, and learnt: it stays.
        let mut world = HealWorld::new(0);
        world.flags = vec![0x15E, 0x189];
        world.map = 0x154;
        heal_first_update(&mut world, ACTOR);
        assert_eq!(
            world.calls,
            ["flag 0x15E", "map", "flag 0x189", "active false"]
        );
        // Healed in the child's map: deleted without asking for the learnt flag.
        let mut world = HealWorld::new(0);
        world.flags = vec![0x15E, 0x189];
        world.map = 0x155;
        heal_first_update(&mut world, ACTOR);
        assert_eq!(
            world.calls,
            ["flag 0x15E", "map", "delete 3", "active false"]
        );
    }

    #[test]
    fn the_pad_asks_the_cast_and_the_cast_flag_starts_the_gathering() {
        let mut world = HealWorld::new(1);
        let answer = heal_on_message(&mut world, ACTOR, Message(0x4B), 0);
        assert_eq!(answer, 1);
        assert_eq!(phase(&world), 2);
        assert_eq!(world.calls, ["active true", "animation 2", "active true"]);
        // The cast flag is not set yet: the phase stays.
        world.calls.clear();
        heal_update(&mut world, ACTOR);
        assert_eq!(phase(&world), 2);
        assert_eq!(world.calls, ["flag 0x9DE"]);
        world.flags = vec![0x9DE];
        world.calls.clear();
        heal_update(&mut world, ACTOR);
        assert_eq!(phase(&world), 3);
        assert_eq!(
            world.calls,
            [
                "flag 0x9DE",
                "pad 16",
                "create 0 60 4660",
                "block",
                "reset",
                "block",
                "tint 125 0",
                "block",
                "scale 0.65",
                "block",
                "begin_fade_in 3",
                "camera 3 3 16 0x800",
                "layer 2",
                "animation 3",
            ]
        );
    }

    #[test]
    fn the_gathering_phases_move_the_column_step_the_effect_and_go_on_when_it_is_over() {
        for (from, to) in [(3, 4), (5, 6), (6, 8)] {
            let mut world = HealWorld::new(from);
            world.time_left = 0.5;
            heal_update(&mut world, ACTOR);
            assert_eq!(phase(&world), from, "time is left in {from}");
            assert_eq!(
                world.calls,
                [
                    "block",
                    "column 1400 500 0 60 10 20 30",
                    "block",
                    "update",
                    "block",
                    "time_left"
                ]
            );
            let mut world = HealWorld::new(from);
            world.time_left = 0.0;
            heal_update(&mut world, ACTOR);
            assert_eq!(phase(&world), to, "no time left in {from}");
        }
        // The held phase fades the sparkles in over four seconds between the step and the test.
        let mut world = HealWorld::new(4);
        heal_update(&mut world, ACTOR);
        assert_eq!(
            world.calls,
            [
                "block",
                "column 1400 500 0 60 10 20 30",
                "block",
                "update",
                "block",
                "fade_in 4",
                "block",
                "time_left"
            ]
        );
        // A time left of exactly 0.0 ends the held phase, a hair above it does not.
        world.time_left = f32::MIN_POSITIVE;
        heal_update(&mut world, ACTOR);
        assert_eq!(phase(&world), 4);
        world.time_left = 0.0;
        heal_update(&mut world, ACTOR);
        assert_eq!(phase(&world), 5);
    }

    #[test]
    fn the_beam_surrounds_the_dinosaur_when_there_is_one() {
        let mut world = HealWorld::new(9);
        world.time_left = 1.0;
        heal_update(&mut world, ACTOR);
        assert_eq!(
            world.calls,
            [
                "find 0x52D",
                "block",
                "radius",
                "sphere 90 0 60 3 false false",
                "block",
                "update",
                "block",
                "time_left"
            ]
        );
        let mut world = HealWorld::new(9);
        world.dinosaur = false;
        heal_update(&mut world, ACTOR);
        assert_eq!(
            world.calls,
            ["find 0x52D", "block", "update", "block", "time_left"]
        );
        // The fade of the beam goes on to the healed phase.
        let mut world = HealWorld::new(10);
        world.time_left = 0.0;
        heal_update(&mut world, ACTOR);
        assert_eq!(phase(&world), 11);
    }

    #[test]
    #[should_panic(expected = "heal spell: no sick dinosaur")]
    fn the_beam_fade_without_the_dinosaur_panics() {
        let mut world = HealWorld::new(10);
        world.dinosaur = false;
        heal_update(&mut world, ACTOR);
    }

    #[test]
    fn the_cancel_releases_the_camera_and_the_cancelled_phase_deletes_the_actor() {
        let mut world = HealWorld::new(3);
        assert_eq!(
            heal_on_message(&mut world, ACTOR, Message::SHOT_END, 0x10),
            4
        );
        assert_eq!(phase(&world), 7);
        assert_eq!(
            world.calls,
            ["release_camera", "cutscene 0x121 0x71", "animation 7"]
        );
        world.calls.clear();
        heal_update(&mut world, ACTOR);
        assert_eq!(world.calls, ["delete 3"]);
        // Another argument answers 3 and does nothing else.
        let mut world = HealWorld::new(3);
        assert_eq!(
            heal_on_message(&mut world, ACTOR, Message::SHOT_END, 0x11),
            3
        );
        assert!(world.calls.is_empty());
    }

    #[test]
    fn the_beam_message_starts_the_beam_only_with_its_argument() {
        let mut world = HealWorld::new(8);
        assert_eq!(heal_on_message(&mut world, ACTOR, Message(0x49), 0x70), 0);
        assert!(world.calls.is_empty());
        assert_eq!(heal_on_message(&mut world, ACTOR, Message(0x49), 0x71), 1);
        assert_eq!(phase(&world), 9);
        assert_eq!(
            world.calls,
            [
                "active true",
                "pad 16",
                "create 0 60 4660",
                "block",
                "reset",
                "block",
                "tint 125 2",
                "block",
                "scale 0.65",
                "block",
                "begin_steady 3",
                "block",
                "randomise 375",
                "block",
                "fill",
                "camera 3 3 0 0x2900",
                "animation 9"
            ]
        );
        assert_eq!(heal_on_message(&mut world, ACTOR, Message(0x4A), 0), 0);
    }

    #[test]
    fn the_last_phases_set_the_flags_that_say_the_child_is_healed() {
        let mut world = HealWorld::new(10);
        set_heal_phase(&mut world, ACTOR, HealPhase::HEALED);
        assert_eq!(
            world.calls,
            [
                "free 0",
                "clear 0x9DE",
                "set 0x9DF",
                "set 0x15E",
                "animation 11"
            ]
        );
        let mut world = HealWorld::new(9);
        set_heal_phase(&mut world, ACTOR, HealPhase::BEAM_FADE);
        assert_eq!(
            world.calls,
            [
                "block",
                "begin_fade_out 3",
                "send 0x52D 0x33 0",
                "animation 10"
            ]
        );
        // A number no phase handles plays its animation only.
        let mut world = HealWorld::new(1);
        set_heal_phase(&mut world, ACTOR, HealPhase(12));
        assert_eq!(world.calls, ["animation 12"]);
        let mut world = HealWorld::new(3);
        set_heal_phase(&mut world, ACTOR, HealPhase::HOLD);
        assert_eq!(
            world.calls,
            ["block", "begin_held 4", "glowbo", "animation 4"]
        );
    }

    #[test]
    fn the_draw_needs_the_effect_and_fetches_its_block_three_times() {
        let mut world = HealWorld::new(3);
        heal_draw(&mut world, ACTOR, &mut DisplayList::default());
        assert_eq!(
            world.calls,
            ["block", "block", "screen_tint", "block", "draw"]
        );
        let mut world = HealWorld::new(3);
        world.effect = None;
        heal_draw(&mut world, ACTOR, &mut DisplayList::default());
        assert_eq!(world.calls, ["block"]);
    }

    #[test]
    fn the_descriptor_names_the_spell_and_its_hooks() {
        let info = heal_spell_entry::<HealWorld>();
        assert_eq!(info.actor_id, ActorId(0x4D8));
        assert!(info.update.is_some() && info.draw.is_some());
        assert!(info.first_update.is_some() && info.on_message.is_some());
    }
}
