//! `subsystems::combat::freeze` (TUs `overlays/su/freezy.c`, `overlays/ch/freezy.c` and
//! `overlays/ch/newfreezy.c`): the freeze's service functions. Wave 4d's step K-freeze ports
//! the eight items below (nine functions of `l9/freeze_block`); the rest of the plan
//! (`freeze_block.md`: the ice block's kind, the freeze entry point; `freeze_chunks.md`: the
//! chunk ice) is later units' and fills [`block`] and [`chunks`] (declared by 4d-0).
//!
//! **What an ice is.** A hit with ice freezes an actor; a deferred call puts an ice block
//! around it, which holds the frozen actor through a link ([`TrackedActor`], the ice's data
//! block 1, [`FreezeEnv::ice_link`]) and releases it again when it thaws or breaks. The items
//! here are what both kinds of ice share: the thaw time, releasing the frozen actor, the
//! freeze's sound, the shatter, the touch's and the shot's reactions, and the restore of the
//! frozen actor's target classes.
//!
//! **Provenance.**
//!
//! | Original | Item |
//! |---|---|
//! | `sufreezy_entrypoint_0`, `_1` | [`start_thaw_timer`] (`_1` hands its register on to `_0`: the ice) |
//! | `sufreezy_entrypoint_2` | [`release_frozen`] |
//! | `sufreezy_entrypoint_3` | [`play_freeze_sound`] |
//! | `sufreezy_entrypoint_4` | [`shatter`] |
//! | `sufreezy_entrypoint_5` | [`finish_toucher`] |
//! | `sufreezy_entrypoint_6` | [`restart_thaw_timer`] (the unread second parameter is dropped) |
//! | `sufreezy_entrypoint_7` | [`pass_hit_to_frozen`] (the unread second parameter is dropped) |
//! | `func_80800068_chnewfreezy` | [`restore_target_classes`] (the chunk ice's copy of the block's `func_8080003C_chfreezy`, which the later unit of the block adds as an alias) |
//! | `func_80800000_chnewfreezy` | [`start_thaw_timer`] (the chunk ice's wrapper of `_1`: its descriptor names the function itself) |
//! | `D_80800300_sufreezy`, `D_80800314_sufreezy`, `D_80800328_sufreezy` | [`FreezeScripts`]'s `freeze_sound`, `shatter_sound`, `shatter_particles` (ROM content: references, O14) |
//!
//! **Equivalence decisions.**
//!
//! - **\[D\] The register the call does not set.** `sufreezy_entrypoint_1` calls `_0` without an
//!   argument, and `_2` and `_7` call helpers without one: the assembly passes the caller's
//!   first register through, which is the ice (an actor for `_0`, `_2`; a marker for `_7`). The
//!   port passes it.
//! - **The world is narrow.** [`FreezeEnv`] holds one method per service the originals call
//!   that the oracle replaces by a stub (random numbers, sounds, particles, messages, the hit
//!   table's match, the handlers' dispatch, eggs), and the data block of the ice. The
//!   framework's own functions (the markers' collidable bit, the actor flags, the draw layers,
//!   the link) run for real on [`ActorWorld`].
//! - **Glitch candidates** (DEVIATIONS §1): the original reads through a null actor in two
//!   places, which the port turns into a panic with a unique message. A frozen actor that is
//!   gone when the ice restores its classes ([`restore_target_classes`]): "freeze: restoring
//!   the classes of a frozen actor that is gone". A shot ice whose frozen actor is gone
//!   ([`pass_hit_to_frozen`]): "freeze: a shot ice without its frozen actor". A touch that
//!   carries no marker ([`finish_toucher`]): "freeze: touched by no marker".
//! - **The saved classes keep four bits** (the ice's presentation word, bits 23 to 20; the
//!   frozen actor's draw layers are eight bits wide): the restore reproduces the loss.

pub mod block;
pub mod chunks;
pub mod chunks_build;

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::draw::set_target_classes;
use crate::actors::framework::flags::{BehaviourFlags, PresentationFlags};
use crate::actors::framework::handlers::ContactSlot;
use crate::actors::framework::handlers::marker_argument;
use crate::actors::framework::kit::link::TrackedActor;
use crate::actors::framework::markers::{MarkerId, set_collidable};
use crate::actors::framework::messages::Message;
use crate::actors::framework::world::{ActorWorld, ParticleScriptRef, SoundScriptRef};
use crate::subsystems::combat::CombatState;
use crate::subsystems::combat::hit_table::HitMatch;
use crate::world::scene::DrawLayerMask;
use bt_core::math::vec3::{ShortVec3, Vec3};

/// T13. The ROM references of the freeze, `Combat::freeze` (the overlays' initialised data: the
/// scripts are places in the tables `bt_game`'s loader fills, O14; the chunk ice's two numbers
/// are the overlay's initialised data).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FreezeScripts {
    /// `D_80800300_sufreezy`: the sound when an actor freezes ([`play_freeze_sound`]).
    pub freeze_sound: SoundScriptRef,
    /// `D_80800314_sufreezy`: the sound of the shatter ([`shatter`]).
    pub shatter_sound: SoundScriptRef,
    /// `D_80800328_sufreezy`: the particles of the shatter ([`shatter`]).
    pub shatter_particles: ParticleScriptRef,
    /// `D_80800748_chfreezy`: the sound when an actor resists the freeze (the freeze entry
    /// point's, a later unit's).
    pub resisted_sound: SoundScriptRef,
    /// T16. The chunk ice's values (`ch/newfreezy.c`'s data).
    pub chunk_ice: chunks::ChunkIceData,
}

/// T14. The ice block's data block 1: 4a's link record.
pub type IceLink = TrackedActor;

/// The world the freeze items need: the framework, the combat state, the ice's data block 1,
/// and one method per original callee that the oracle replaces by a stub (R-reach).
pub trait FreezeEnv: ActorWorld + CombatState {
    /// The ice's data block 1, the link to the frozen actor (`func_80100094(ice, 1)`): a copy of
    /// the record. The originals ask for the block each time they use it; so do the items.
    fn ice_link(&mut self, ice: ActorIndex) -> IceLink;

    /// Stores the record into the block the last [`ice_link`](Self::ice_link) gave.
    fn set_ice_link(&mut self, ice: ActorIndex, link: IceLink);

    /// `func_800DC178`. A random float between the bounds (the primary stream).
    fn random_in(&mut self, lo: f32, hi: f32) -> f32;

    /// `_subaddieaudioquick_entrypoint_2`. Plays a one-shot sound of an actor, at a position or
    /// not placed.
    fn play_one_shot(&mut self, actor: ActorIndex, position: Option<&Vec3>, sound: SoundScriptRef);

    /// `func_800BBCB8`. Runs a particle script at an actor's position (the original passes it
    /// as the point too) and scale: the count of the particles.
    fn create_particles(&mut self, actor: ActorIndex, count: i32, script: ParticleScriptRef);

    /// `func_801094E0`. A flash of the hit effect at an actor's position, of a scale.
    fn spawn_hit_flash(&mut self, actor: ActorIndex, scale: f32);

    /// `_sueggmisc_entrypoint_0`. Whether the marker is an egg's.
    fn is_egg(&mut self, marker: MarkerId) -> bool;

    /// `func_8010108C`. Sends a message to an actor; the reply.
    fn send_message(&mut self, actor: ActorIndex, message: Message, argument: i32) -> i32;

    /// `func_8010114C`. Sends a message to the actor of a marker; the reply.
    fn send_to_marker(&mut self, marker: MarkerId, message: Message, argument: i32) -> i32;

    /// `_glhittableDll_entrypoint_4`. The first rule of the target's row that matches the
    /// attacker.
    fn match_hit(&mut self, attacker: MarkerId, target: MarkerId) -> HitMatch;

    /// `func_800EB2DC`. Tells the marker's handlers of a hit by the attacker.
    fn dispatch_hit(&mut self, marker: MarkerId, attacker: Option<MarkerId>, hit: HitMatch);

    /// `func_800EB210`. Tells the marker's handlers of a contact.
    fn dispatch_contact(&mut self, marker: MarkerId, other: Option<MarkerId>, slot: ContactSlot);
}

/// The space and effect services the ice block ([`block::BlockIceEnv`]) and the chunk ice
/// ([`chunks::ChunkIceEnv`]) both call: the same callees with the same signatures, so a world that
/// is both answers them in one place.
pub trait IceEffectServices {
    /// `func_800D8FF8`: the frame's time step in seconds.
    fn frame_delta(&mut self) -> f32;

    /// `func_80103DFC`: the centre of the actor's model in the world.
    fn frozen_model_centre(&mut self, actor: ActorIndex) -> Vec3;

    /// `func_800EC708`: a marker's radius.
    fn marker_radius(&mut self, marker: MarkerId) -> f32;

    /// `_sudeflect_entrypoint_0`: pushes what comes near a point away from it.
    fn deflect_around(&mut self, point: &Vec3, inner: f32, outer: f32, mode: i32);

    /// `func_800E3980`: where the view is.
    fn view_position(&mut self) -> Vec3;

    /// `_fxtwinkle_entrypoint_1`: a twinkle of a sprite at a point.
    fn spawn_twinkle(&mut self, position: &Vec3, sprite: i32);
}

impl BehaviourFlags {
    /// Bit 24 (the original's byte +0x74, bit 0): the actor resists the next freeze (N19).
    pub fn resists_freeze(self) -> bool {
        self.0 & 1 << 24 != 0
    }

    /// Sets or clears bit 24; the other bits stay.
    pub fn set_resists_freeze(&mut self, on: bool) {
        self.0 = (self.0 & !(1 << 24)) | u32::from(on) << 24;
    }
}

impl PresentationFlags {
    /// Bit 2: the actor is frozen (N18; the original's byte +0x7B bit 2, "spawned" in an older
    /// reading).
    pub fn frozen(self) -> bool {
        self.0 & 1 << 2 != 0
    }

    /// Sets or clears [`frozen`](Self::frozen); the other bits stay.
    pub fn set_frozen(&mut self, on: bool) {
        self.0 = (self.0 & !(1 << 2)) | u32::from(on) << 2;
    }

    /// Bits 23 to 20: the target classes an ice saved from the actor it holds (N20; the
    /// original's byte +0x79, high nibble).
    pub fn saved_target_classes(self) -> u8 {
        (self.0 >> 20 & 0xF) as u8
    }

    /// Stores the low four bits of `classes` in bits 23 to 20; the other bits stay.
    pub fn set_saved_target_classes(&mut self, classes: u8) {
        self.0 = (self.0 & !(0xF << 20)) | (u32::from(classes) & 0xF) << 20;
    }
}

/// The lower and upper bound of the thaw time, in seconds (literals of the code).
const THAW_SECONDS: (f32, f32) = (6.0, 10.0);

/// The factor of the shatter's flash over the ice's scale (a literal of the code).
const FLASH_SCALE: f32 = 1.4;

/// F12. The ice's thaw time: 6 to 10 seconds in its `timer`.
#[doc(alias = "sufreezy_entrypoint_0")]
#[doc(alias = "sufreezy_entrypoint_1")]
#[doc(alias = "func_80800000_chnewfreezy")]
pub fn start_thaw_timer<W: FreezeEnv>(world: &mut W, ice: ActorIndex) {
    let seconds = world.random_in(THAW_SECONDS.0, THAW_SECONDS.1);
    world.actors_mut().get_mut(ice).timer = seconds;
}

/// F13. Lets the frozen actor go: the ice is no longer collidable; the actor (if the link still
/// has it) is unfrozen, animated, collidable and gets [`Message::STAND_TO`]; the link is
/// cleared.
#[doc(alias = "sufreezy_entrypoint_2")]
pub fn release_frozen<W: FreezeEnv>(world: &mut W, ice: ActorIndex) {
    let mut link = world.ice_link(ice);
    let frozen = link.actor(world.framework());
    world.set_ice_link(ice, link);
    set_collidable(world, ice, false);
    if let Some(frozen) = frozen {
        world
            .actors_mut()
            .get_mut(frozen)
            .presentation
            .set_frozen(false);
        world.actors_mut().get_mut(frozen).freeze_animation(false);
        set_collidable(world, frozen, true);
        world.send_message(frozen, Message::STAND_TO, 0);
    }
    let mut link = world.ice_link(ice);
    link.clear();
    world.set_ice_link(ice, link);
}

/// F14. The sound of an actor freezing, not placed.
#[doc(alias = "sufreezy_entrypoint_3")]
pub fn play_freeze_sound<W: FreezeEnv>(world: &mut W, actor: ActorIndex) {
    let sound = world.combat().freeze.freeze_sound;
    world.play_one_shot(actor, None, sound);
}

/// F15. Particles, the shatter sound and a flash at the ice (the marker of the ice block).
#[doc(alias = "sufreezy_entrypoint_4")]
pub fn shatter<W: FreezeEnv>(world: &mut W, ice: MarkerId, pieces: i32) {
    let actor = world.actors().of_marker(world.markers(), ice);
    let scale = world.actors().get(actor).scale;
    let particles = world.combat().freeze.shatter_particles;
    world.create_particles(actor, pieces, particles);
    let sound = world.combat().freeze.shatter_sound;
    world.play_one_shot(actor, None, sound);
    world.spawn_hit_flash(actor, scale * FLASH_SCALE);
}

/// F16. A touch of the ice: it is no longer collidable, and an egg that touched it is finished.
///
/// # Panics
///
/// With "freeze: touched by no marker" without a toucher (the original reads through a null
/// marker; a glitch candidate).
#[doc(alias = "sufreezy_entrypoint_5")]
pub fn finish_toucher<W: FreezeEnv>(world: &mut W, ice: MarkerId, toucher: Option<MarkerId>) {
    let actor = world.actors().of_marker(world.markers(), ice);
    set_collidable(world, actor, false);
    let toucher = toucher.expect("freeze: touched by no marker");
    if world.is_egg(toucher) {
        world.send_to_marker(toucher, Message::TARGET_DETONATE, 0);
    }
}

/// F17. A strike on the ice restarts its thaw time (the striker is not read).
#[doc(alias = "sufreezy_entrypoint_6")]
pub fn restart_thaw_timer<W: FreezeEnv>(world: &mut W, ice: MarkerId) {
    let actor = world.actors().of_marker(world.markers(), ice);
    let seconds = world.random_in(THAW_SECONDS.0, THAW_SECONDS.1);
    world.actors_mut().get_mut(actor).timer = seconds;
}

/// F18. A shot at the ice passes to the frozen actor as a hit of the ice: the ice is no longer
/// collidable, the actor collidable, animated and unfrozen, it gets [`Message::STAND_TO`], then
/// the hit table's match of the ice against it goes to its handlers (a hit when the match is a
/// cell, else a shot contact), and the link is cleared.
///
/// # Panics
///
/// With "freeze: a shot ice without its frozen actor" when the link no longer has the frozen
/// actor (the original sets a bit through a null actor; a glitch candidate).
#[doc(alias = "sufreezy_entrypoint_7")]
pub fn pass_hit_to_frozen<W: FreezeEnv>(world: &mut W, ice: MarkerId) {
    let block = world.actors().of_marker(world.markers(), ice);
    let mut link = world.ice_link(block);
    let frozen = link.actor(world.framework());
    world.set_ice_link(block, link);
    set_collidable(world, block, false);
    let frozen = frozen.expect("freeze: a shot ice without its frozen actor");
    set_collidable(world, frozen, true);
    world.actors_mut().get_mut(frozen).freeze_animation(false);
    world
        .actors_mut()
        .get_mut(frozen)
        .presentation
        .set_frozen(false);
    world.send_message(frozen, Message::STAND_TO, 0);
    let victim = world
        .actors()
        .get(frozen)
        .marker
        .expect("freeze: the frozen actor has a marker");
    let hit = world.match_hit(ice, victim);
    if hit.is_cell() {
        world.dispatch_hit(victim, Some(ice), hit);
    } else {
        world.dispatch_contact(victim, Some(ice), ContactSlot::SHOT);
    }
    let mut link = world.ice_link(block);
    link.clear();
    world.set_ice_link(block, link);
}

/// F6. Freezes an actor at a hit point, unless it is being deleted or is frozen already; an
/// actor that resists loses its resistance (and a sound) instead. A frozen actor stops
/// animating and colliding, hears [`Message::STAND_DOWN`], and a deferred call
/// ([`block::encase`]) puts ice around it.
#[doc(alias = "chfreezy_entrypoint_1")]
pub fn freeze<W: block::BlockIceEnv>(world: &mut W, actor: ActorIndex, point: &ShortVec3) {
    if world.actors().get(actor).lifecycle.pending_delete() {
        return;
    }
    if world.actors().get(actor).behaviour.resists_freeze() {
        world
            .actors_mut()
            .get_mut(actor)
            .behaviour
            .set_resists_freeze(false);
        let position = world.actors().get(actor).position;
        let sound = world.combat().freeze.resisted_sound;
        world.play_one_shot(actor, Some(&position), sound);
    } else if !world.actors().get(actor).presentation.frozen() {
        world
            .actors_mut()
            .get_mut(actor)
            .presentation
            .set_frozen(true);
        world.actors_mut().get_mut(actor).freeze_animation(true);
        set_collidable(world, actor, false);
        world.send_message(actor, Message::STAND_DOWN, 0);
        play_freeze_sound(world, actor);
        let marker = world.actors().get(actor).marker;
        let words = [
            marker_argument(marker) as u32,
            0,
            i32::from(point.x) as u32,
            i32::from(point.y) as u32,
            i32::from(point.z) as u32,
        ];
        world.deferred_mut().push(block::encase::<W>, &words);
    }
}

/// F3. Gives the frozen actor the target classes the ice saved (the low four bits of its
/// presentation word's bits 23 to 20).
///
/// # Panics
///
/// With "freeze: restoring the classes of a frozen actor that is gone" when the link no longer
/// has the actor (the original reads through a null actor; a glitch candidate).
#[doc(alias = "func_80800068_chnewfreezy")]
#[doc(alias = "func_8080003C_chfreezy")]
pub fn restore_target_classes<W: FreezeEnv>(world: &mut W, ice: ActorIndex) {
    let mut link = world.ice_link(ice);
    let frozen = link.actor(world.framework());
    world.set_ice_link(ice, link);
    let frozen = frozen.expect("freeze: restoring the classes of a frozen actor that is gone");
    let saved = world.actors().get(ice).presentation.saved_target_classes();
    set_target_classes(world.framework_mut(), frozen, DrawLayerMask(saved));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::framework::array::{Actor, Actors};
    use crate::actors::framework::kind::{ActorId, ActorInfo, KindRef};
    use crate::actors::framework::world::Framework;

    /// The ice is actor 0 (marker 0), the frozen actor actor 1 (marker 1); the world logs what
    /// the services are asked.
    struct Probe {
        framework: Framework,
        combat: crate::subsystems::combat::Combat,
        link: IceLink,
        random: f32,
        hit: HitMatch,
        egg: bool,
        log: Vec<String>,
        queue: crate::actors::framework::deferred::DeferredCalls<Probe>,
    }

    fn probe() -> Probe {
        let mut framework = Framework {
            actors: Actors::from_actors(vec![
                Actor {
                    marker: Some(MarkerId(0)),
                    scale: 2.0,
                    ..Actor::default()
                },
                Actor {
                    marker: Some(MarkerId(1)),
                    ..Actor::default()
                },
            ]),
            ..Framework::default()
        };
        framework.markers.get_mut(MarkerId(0)).actor_slot = 0;
        framework.markers.get_mut(MarkerId(1)).actor_slot = 1 << 5;
        framework.markers.get_mut(MarkerId(1)).stamp.0 = 0x246;
        Probe {
            framework,
            combat: crate::subsystems::combat::Combat::default(),
            link: IceLink {
                marker: Some(MarkerId(1)),
                number: 0x123,
            },
            random: 7.5,
            hit: HitMatch::cell(1, 2),
            egg: true,
            log: Vec::new(),
            queue: Default::default(),
        }
    }

    impl ActorWorld for Probe {
        fn framework(&self) -> &Framework {
            &self.framework
        }
        fn framework_mut(&mut self) -> &mut Framework {
            &mut self.framework
        }
        fn kind_info(&mut self, _: KindRef) -> &ActorInfo<Self> {
            unreachable!("the freeze asks no kind")
        }
        fn kind_of(&mut self, _: ActorId) -> Option<KindRef> {
            unreachable!("the freeze asks no kind")
        }
    }

    impl CombatState for Probe {
        fn combat(&self) -> &crate::subsystems::combat::Combat {
            &self.combat
        }
        fn combat_mut(&mut self) -> &mut crate::subsystems::combat::Combat {
            &mut self.combat
        }
    }

    impl crate::actors::framework::world::DeferredWorld for Probe {
        fn deferred(&self) -> &crate::actors::framework::deferred::DeferredCalls<Self> {
            &self.queue
        }
        fn deferred_mut(&mut self) -> &mut crate::actors::framework::deferred::DeferredCalls<Self> {
            &mut self.queue
        }
    }

    /// The block's services: none is reached by the tests of the descriptor.
    impl block::BlockIceEnv for Probe {
        fn spawn_chunk_ice(
            &mut self,
            _: MarkerId,
            _: bt_core::math::vec3::IntVec3,
        ) -> Option<ActorIndex> {
            unreachable!()
        }
        fn spawn_block_actor(&mut self, _: ActorIndex) -> Option<ActorIndex> {
            unreachable!()
        }
    }

    impl super::IceEffectServices for Probe {
        fn frame_delta(&mut self) -> f32 {
            unreachable!()
        }

        fn frozen_model_centre(&mut self, _: ActorIndex) -> Vec3 {
            unreachable!()
        }

        fn marker_radius(&mut self, _: MarkerId) -> f32 {
            unreachable!()
        }

        fn deflect_around(&mut self, _: &Vec3, _: f32, _: f32, _: i32) {
            unreachable!()
        }

        fn view_position(&mut self) -> Vec3 {
            unreachable!()
        }

        fn spawn_twinkle(&mut self, _: &Vec3, _: i32) {
            unreachable!()
        }
    }

    #[test]
    fn the_block_kind_names_its_actor_and_marker_kind() {
        let info = block::block_entry::<Probe>();
        assert_eq!(info.actor_id, ActorId(0x363));
        assert_eq!(info.marker_kind, 0x2F6);
        assert!(info.update.is_some() && info.first_update.is_some() && info.on_message.is_some());
        assert!(info.draw.is_none() && info.on_remove.is_none());
    }

    impl FreezeEnv for Probe {
        fn ice_link(&mut self, _: ActorIndex) -> IceLink {
            self.log.push("link".into());
            self.link
        }
        fn set_ice_link(&mut self, _: ActorIndex, link: IceLink) {
            self.link = link;
        }
        fn random_in(&mut self, lo: f32, hi: f32) -> f32 {
            self.log.push(format!("random {lo} {hi}"));
            self.random
        }
        fn play_one_shot(&mut self, actor: ActorIndex, at: Option<&Vec3>, sound: SoundScriptRef) {
            self.log
                .push(format!("sound {} {} {}", actor.0, at.is_some(), sound.0));
        }
        fn create_particles(&mut self, actor: ActorIndex, count: i32, script: ParticleScriptRef) {
            self.log
                .push(format!("particles {} {count} {}", actor.0, script.0));
        }
        fn spawn_hit_flash(&mut self, actor: ActorIndex, scale: f32) {
            self.log.push(format!("flash {} {scale}", actor.0));
        }
        fn is_egg(&mut self, marker: MarkerId) -> bool {
            self.log.push(format!("egg {}", marker.0));
            self.egg
        }
        fn send_message(&mut self, actor: ActorIndex, message: Message, argument: i32) -> i32 {
            self.log
                .push(format!("message {} {} {argument}", actor.0, message.0));
            0
        }
        fn send_to_marker(&mut self, marker: MarkerId, message: Message, argument: i32) -> i32 {
            self.log
                .push(format!("to marker {} {} {argument}", marker.0, message.0));
            0
        }
        fn match_hit(&mut self, attacker: MarkerId, target: MarkerId) -> HitMatch {
            self.log.push(format!("match {} {}", attacker.0, target.0));
            self.hit
        }
        fn dispatch_hit(&mut self, marker: MarkerId, attacker: Option<MarkerId>, hit: HitMatch) {
            self.log.push(format!(
                "hit {} {:?} {}",
                marker.0,
                attacker.map(|a| a.0),
                hit.0
            ));
        }
        fn dispatch_contact(
            &mut self,
            marker: MarkerId,
            other: Option<MarkerId>,
            slot: ContactSlot,
        ) {
            self.log.push(format!(
                "contact {} {:?} {}",
                marker.0,
                other.map(|m| m.0),
                slot.0
            ));
        }
    }

    #[test]
    fn the_frozen_bit_is_bit_two() {
        let mut flags = PresentationFlags(0xFFFF_FFFB);
        assert!(!flags.frozen());
        flags.set_frozen(true);
        assert_eq!(flags.0, 0xFFFF_FFFF);
        flags.set_frozen(false);
        assert_eq!(flags.0, 0xFFFF_FFFB);
    }

    #[test]
    fn the_saved_classes_are_bits_twenty_to_twenty_three() {
        let mut flags = PresentationFlags(0x00F0_0000);
        assert_eq!(flags.saved_target_classes(), 0xF);
        flags.set_saved_target_classes(0x35);
        assert_eq!(flags.0, 0x0050_0000);
        flags.set_saved_target_classes(0);
        assert_eq!(flags.0, 0);
    }

    #[test]
    fn the_thaw_time_is_six_to_ten_seconds() {
        let mut world = probe();
        start_thaw_timer(&mut world, ActorIndex(0));
        assert_eq!(world.framework.actors.get(ActorIndex(0)).timer, 7.5);
        world.random = 9.0;
        restart_thaw_timer(&mut world, MarkerId(1));
        assert_eq!(world.framework.actors.get(ActorIndex(1)).timer, 9.0);
        assert_eq!(world.log, ["random 6 10", "random 6 10"]);
    }

    #[test]
    fn the_freeze_sound_is_not_placed() {
        let mut world = probe();
        world.combat.freeze.freeze_sound = SoundScriptRef(5);
        play_freeze_sound(&mut world, ActorIndex(1));
        assert_eq!(world.log, ["sound 1 false 5"]);
    }

    #[test]
    fn the_shatter_has_particles_a_sound_and_a_larger_flash() {
        let mut world = probe();
        world.combat.freeze.shatter_sound = SoundScriptRef(6);
        world.combat.freeze.shatter_particles = ParticleScriptRef(7);
        shatter(&mut world, MarkerId(0), 16);
        assert_eq!(
            world.log,
            ["particles 0 16 7", "sound 0 false 6", "flash 0 2.8"]
        );
    }

    #[test]
    fn a_touch_finishes_an_egg_and_turns_the_ice_off() {
        let mut world = probe();
        world
            .framework
            .markers
            .get_mut(MarkerId(0))
            .packed
            .set_collidable(true);
        finish_toucher(&mut world, MarkerId(0), Some(MarkerId(1)));
        assert_eq!(world.log, ["egg 1", "to marker 1 5 0"]);
        assert!(!world.framework.markers.get(MarkerId(0)).packed.collidable());
        world.egg = false;
        world.log.clear();
        finish_toucher(&mut world, MarkerId(0), Some(MarkerId(1)));
        assert_eq!(world.log, ["egg 1"]);
    }

    #[test]
    #[should_panic(expected = "freeze: touched by no marker")]
    fn a_touch_without_a_marker_panics() {
        finish_toucher(&mut probe(), MarkerId(0), None);
    }

    #[test]
    fn releasing_lets_the_frozen_actor_go() {
        let mut world = probe();
        {
            let frozen = world.framework.actors.get_mut(ActorIndex(1));
            frozen.presentation.set_frozen(true);
            frozen.freeze_animation(true);
        }
        world
            .framework
            .markers
            .get_mut(MarkerId(0))
            .packed
            .set_collidable(true);
        release_frozen(&mut world, ActorIndex(0));
        let frozen = world.framework.actors.get(ActorIndex(1));
        assert!(!frozen.presentation.frozen());
        assert!(frozen.behaviour.animates());
        assert!(world.framework.markers.get(MarkerId(1)).packed.collidable());
        assert!(!world.framework.markers.get(MarkerId(0)).packed.collidable());
        assert_eq!(world.link, IceLink::default());
        assert_eq!(world.log, ["link", "message 1 4 0", "link"]);
    }

    #[test]
    fn releasing_with_a_stale_link_only_clears_it() {
        let mut world = probe();
        world.link.number = 0x124;
        release_frozen(&mut world, ActorIndex(0));
        assert_eq!(world.link, IceLink::default());
        assert_eq!(world.log, ["link", "link"]);
    }

    #[test]
    fn a_shot_passes_the_hit_to_the_frozen_actor() {
        let mut world = probe();
        pass_hit_to_frozen(&mut world, MarkerId(0));
        assert_eq!(
            world.log,
            [
                "link",
                "message 1 4 0",
                "match 0 1",
                &format!("hit 1 Some(0) {}", HitMatch::cell(1, 2).0),
                "link"
            ]
        );
        assert_eq!(world.link, IceLink::default());
        let mut world = probe();
        world.hit = HitMatch::NO_RULE;
        pass_hit_to_frozen(&mut world, MarkerId(0));
        assert_eq!(world.log[3], "contact 1 Some(0) 2");
    }

    #[test]
    #[should_panic(expected = "freeze: a shot ice without its frozen actor")]
    fn a_shot_without_a_frozen_actor_panics() {
        let mut world = probe();
        world.link = IceLink::default();
        pass_hit_to_frozen(&mut world, MarkerId(0));
    }

    #[test]
    fn restoring_gives_the_actor_the_saved_classes() {
        let mut world = probe();
        world.framework.actors.get_mut(ActorIndex(0)).presentation.0 = 0x00B0_0000;
        restore_target_classes(&mut world, ActorIndex(0));
        let layers = world
            .framework
            .markers
            .get(MarkerId(1))
            .packed
            .draw_layers();
        assert_eq!(layers, DrawLayerMask(0xB));
    }

    #[test]
    #[should_panic(expected = "freeze: restoring the classes of a frozen actor that is gone")]
    fn restoring_without_a_frozen_actor_panics() {
        let mut world = probe();
        world.link = IceLink::default();
        restore_target_classes(&mut world, ActorIndex(0));
    }
}
