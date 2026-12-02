//! `subsystems::effects::mumbo_magic::spell_bag` (`overlays/ch/jujubagfx.c`, overlay `chjujubagfx`;
//! plan `4d/l5/mumbo_magic.md`, F24 to F30): the visual effect of Mumbo's juju bag spell.
//!
//! The bag is an actor (0x2F9) that runs a [`MagicEffect`](super::effect::MagicEffect) of ten sparkles around itself while it
//! follows the player (as Mumbo) or the Mumbo NPC. State 2 starts the effect (a fade-in), state 3
//! holds it, and the cue flag 0x9F3 starts state 4, which fades it out; the bag removes itself when
//! the intensity has fallen below 0.05.
//!
//! - **\[E\]** The services the bag asks beyond the effect's are [`SpellBagServices`]'s, one method
//!   per original callee; the actor's own fields are the framework's ([`ActorWorld`](crate::actors::framework::world::ActorWorld)) and the
//!   spawn and the state change are [`EffectActorWorld`]'s. The Mumbo NPC's bag point is wave 5's
//!   ([`NpcMumboWorld`], R-up).
//! - **\[D\]** The descriptor's data (the ids, the model, the flags, the generic hooks
//!   `func_80105834` and `func_80107C2C`) is initialised data of the build (`bt_game`'s
//!   registration), as the feathers'; [`spell_bag_info`] sets the update, the draw, the removal and
//!   the first update.
//! - **\[D\]** The vectors the spheres are turned and offset by (`D_808004B8_chjujubagfx`,
//!   `D_808004C4_chjujubagfx`) are ROM content, [`BagVectors`] of the world (O14).
//! - **\[D\]** The bag's hooks are `pub` so that the oracle's adapters reach them.
//! - **\[G\]** A bag that finds no Mumbo NPC (the original reads the marker of a missing actor), or
//!   updates without its effect, panics with a unique message (DEVIATIONS rows).

use super::effect::{
    MagicBounds, create_magic_effect, draw_magic_effect, free_magic_effect, reset_magic_effect,
    update_magic_effect, update_magic_sphere, with_magic_effect,
};
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::deferred::DeferredHook;
use crate::actors::framework::draw::DrawHook;
use crate::actors::framework::kind::{ActorId, ActorInfo};
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::world::DeferredWorld;
use crate::actors::player::effects::freeze::EffectActorWorld;
use crate::subsystems::progress::GameFlag;
use bt_core::math::vec3::Vec3;
use bt_render::gfx::display_list::DisplayList;

/// The id of the spell bag's actor.
pub const SPELL_BAG: ActorId = ActorId(0x2F9);
/// The id of the Mumbo NPC the bag follows when the player is not Mumbo.
const MUMBO_NPC: ActorId = ActorId(0x190);
/// The player's transformation that is Mumbo himself.
const MUMBO_TRANSFORMATION: i32 = 0xD;
/// The anchor of the main player the bag follows when the player is Mumbo.
const PLAYER_ANCHOR: i32 = 1;
/// The cue flag: set while the spell is cast, cleared to start the fade-out.
const CAST_CUE: GameFlag = GameFlag(0x9F3);
/// The data block of the actor that holds the effect.
const EFFECT_BLOCK: u32 = 1;
/// The sparkles of the effect.
const SPARKLES: i32 = 10;
/// The sprite asset of the sparkles.
const SPARKLE_SPRITE: i16 = 0x9E4;
/// The scale of the sparkles.
const SPARKLE_SCALE: f32 = 0.15;
/// The elevations the sparkles start at, 0 to this.
const START_ELEVATION: f32 = 360.0;
/// The time of the fade-in and of the fade-out.
const FADE_TIME: f32 = 0.5;
/// The time of the steady state.
const STEADY_TIME: f32 = 10.0;
/// The radius of the sphere the sparkles swirl on.
const SPHERE_RADIUS: f32 = 28.0;
/// The intensity below which a fading bag is removed.
const REMOVAL_INTENSITY: f32 = 0.05;
/// The lifecycle bit that stops the following (bit 20 of +0x64).
const FOLLOW_STOPPED: u32 = 1 << 20;

/// The bag's state in which the effect starts and fades in.
const STATE_CASTING: i32 = 2;
/// The state in which the effect is steady.
const STATE_HOLDING: i32 = 3;
/// The state in which the effect fades out.
const STATE_FADING: i32 = 4;

/// The two vectors the bag's spheres are turned and offset by (`D_808004B8_chjujubagfx`,
/// `D_808004C4_chjujubagfx`): ROM content, read from the build by the world.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BagVectors {
    /// The rotation (Euler angles) of the sparkles' points (`D_808004B8_chjujubagfx`).
    pub rotation: Vec3,
    /// The offset added to them (`D_808004C4_chjujubagfx`).
    pub offset: Vec3,
}

/// R-up (wave 5's `actors::npc::mumbo`): the Mumbo NPC's point that the bag follows.
pub trait NpcMumboWorld {
    /// `chnewmumbo_entrypoint_0`. Where the NPC Mumbo's bag is (the original copies a vector of the
    /// NPC's data block to the caller's).
    fn npc_mumbo_bag_point(&mut self, mumbo: ActorIndex) -> Vec3;
}

/// What the bag asks of the rest of the game, one method per original callee.
pub trait SpellBagServices {
    /// The bag's two vectors (ROM content, O14).
    fn bag_vectors(&self) -> &BagVectors;
    /// `func_8010D278`. The main player's transformation.
    fn main_player_transformation(&mut self) -> i32;
    /// `func_8008FE94`. Where an anchor of the main player is (the original writes it to the
    /// caller's vector).
    fn main_player_anchor(&mut self, anchor: i32) -> Vec3;
    /// `_subaddiefind_entrypoint_0` (`kit::find::nearest_to_point`) and the marker of the actor it
    /// found. The nearest live actor of an id to a point; `None` where there is none.
    fn nearest_actor_marker(&mut self, position: &Vec3, actor_id: ActorId) -> Option<MarkerId>;
    /// `func_80106790`. The actor of a marker.
    fn actor_of_marker(&mut self, marker: MarkerId) -> ActorIndex;
    /// `func_800DA298`. A game flag.
    fn game_flag(&mut self, flag: GameFlag) -> bool;
    /// `func_800DA524`. Clears a game flag.
    fn clear_game_flag(&mut self, flag: GameFlag);
}

/// What the bag functions need of the world (plan §4, the stand-in `BagBounds`).
pub trait BagBounds:
    MagicBounds + EffectActorWorld + DeferredWorld + NpcMumboWorld + SpellBagServices
{
}

impl<W> BagBounds for W where
    W: MagicBounds + EffectActorWorld + DeferredWorld + NpcMumboWorld + SpellBagServices
{
}

/// F24. The bag's descriptor (`chjujubagfx_entrypoint_0`, `D_80800470_chjujubagfx`): its id and its
/// hooks, the update, the draw, the removal and the first update. The rest of the descriptor is
/// initialised data of the build (`bt_game`'s registration).
#[doc(alias = "chjujubagfx_entrypoint_0")]
pub fn spell_bag_info<W: BagBounds>() -> ActorInfo<W> {
    let draw: DrawHook<W> = bag_draw::<W>;
    ActorInfo {
        actor_id: SPELL_BAG,
        update: Some(bag_update::<W>),
        draw: Some(draw),
        on_remove: Some(bag_on_remove::<W>),
        first_update: Some(bag_first_update::<W>),
        ..ActorInfo::default()
    }
}

/// F25. Puts the bag in a state (the animation's start): state 2 makes the effect (ten sparkles,
/// full set-up, a fade-in of half a second, intensity 0, no music), state 4 clears the cue, starts
/// the fade-out and stops the following.
#[doc(alias = "func_8080000C_chjujubagfx")]
pub fn set_bag_state<W: BagBounds>(world: &mut W, actor: ActorIndex, state: i32) {
    world.start_state(actor, state);
    match state {
        STATE_CASTING => {
            create_magic_effect(world, actor, EFFECT_BLOCK, SPARKLES, SPARKLE_SPRITE);
            world
                .magic_effect_mut(actor, EFFECT_BLOCK)
                .expect("the spell bag's effect is made");
            with_magic_effect(world, actor, EFFECT_BLOCK, |world, effect| {
                reset_magic_effect(world, effect);
                effect.set_scale(SPARKLE_SCALE);
                effect.fill();
                effect.randomise(world.rng_mut(), START_ELEVATION);
                effect.begin_fade_in(FADE_TIME);
                effect.set_intensity(0.0);
                effect.set_music_mode(0);
            });
        }
        STATE_FADING => {
            world.clear_game_flag(CAST_CUE);
            world
                .magic_effect_mut(actor, EFFECT_BLOCK)
                .expect("the spell bag has its effect")
                .begin_fade_out(FADE_TIME);
            world.actors_mut().get_mut(actor).lifecycle.0 |= FOLLOW_STOPPED;
        }
        _ => {}
    }
}

/// F25b. The bag's first update: attaches it to the Mumbo NPC (the nearest) or, when the player is
/// Mumbo, to the player's anchor; the following is on; then the casting state.
///
/// # Panics
///
/// If the player is not Mumbo and no Mumbo NPC is found (the original reads the marker of a missing
/// actor).
#[doc(alias = "func_80800100_chjujubagfx")]
pub fn bag_first_update<W: BagBounds>(world: &mut W, actor: ActorIndex) {
    if world.main_player_transformation() != MUMBO_TRANSFORMATION {
        let position = world.actors().get(actor).position;
        let marker = world
            .nearest_actor_marker(&position, MUMBO_NPC)
            .expect("no Mumbo NPC for the spell bag");
        world.actors_mut().get_mut(actor).partner = Some(marker);
    } else {
        let anchor = world.main_player_anchor(PLAYER_ANCHOR);
        world.actors_mut().get_mut(actor).position = anchor;
    }
    world.actors_mut().get_mut(actor).lifecycle.0 &= !FOLLOW_STOPPED;
    set_bag_state(world, actor, STATE_CASTING);
}

/// F27. The bag is removed: its effect is freed if it has one.
#[doc(alias = "func_80800174_chjujubagfx")]
pub fn bag_on_remove<W: BagBounds>(world: &mut W, actor: ActorIndex) {
    if world.magic_effect_mut(actor, EFFECT_BLOCK).is_some() {
        free_magic_effect(world, actor, EFFECT_BLOCK);
    }
}

/// The bag follows its owner: the NPC Mumbo's bag point, or the main player's anchor when the
/// player is Mumbo.
fn follow_owner<W: BagBounds>(world: &mut W, actor: ActorIndex) {
    if world.main_player_transformation() != MUMBO_TRANSFORMATION {
        if let Some(marker) = world.actors().get(actor).partner {
            let mumbo = world.actor_of_marker(marker);
            let point = world.npc_mumbo_bag_point(mumbo);
            world.actors_mut().get_mut(actor).position = point;
        }
    } else {
        let anchor = world.main_player_anchor(PLAYER_ANCHOR);
        world.actors_mut().get_mut(actor).position = anchor;
    }
}

/// A frame of the effect around the bag: the effect's update, then its sparkles on the sphere
/// around the bag, offset and turned by the bag's vectors.
fn run_effect<W: BagBounds>(world: &mut W, actor: ActorIndex) {
    let centre = world.actors().get(actor).position;
    let BagVectors { rotation, offset } = *world.bag_vectors();
    with_magic_effect(world, actor, EFFECT_BLOCK, |world, effect| {
        update_magic_effect(world, effect);
        update_magic_sphere(
            world,
            effect,
            SPHERE_RADIUS,
            0,
            SPARKLES,
            &centre,
            Some(&offset),
            Some(&rotation),
        );
    });
}

/// F26. The bag's update: the cue starts the fade-out; the bag follows its owner unless stopped;
/// then by state: casting runs the effect and, when its time is exactly 0, makes it steady for ten
/// seconds and holds; holding runs it; fading runs it and removes the bag below an intensity of
/// 0.05.
///
/// # Panics
///
/// If the bag has no effect.
#[doc(alias = "func_808001A8_chjujubagfx")]
pub fn bag_update<W: BagBounds>(world: &mut W, actor: ActorIndex) {
    world
        .magic_effect_mut(actor, EFFECT_BLOCK)
        .expect("the spell bag has its effect");
    if world.game_flag(CAST_CUE) {
        set_bag_state(world, actor, STATE_FADING);
    }
    if world.actors().get(actor).lifecycle.0 & FOLLOW_STOPPED == 0 {
        follow_owner(world, actor);
    }
    match world.actors().get(actor).territory.kind_state() as i32 {
        STATE_CASTING => {
            run_effect(world, actor);
            let effect = world.detach_magic_effect(actor, EFFECT_BLOCK);
            let finished = effect.time_left() == 0.0;
            world.attach_magic_effect(actor, EFFECT_BLOCK, effect);
            if finished {
                with_magic_effect(world, actor, EFFECT_BLOCK, |_, effect| {
                    effect.begin_steady(STEADY_TIME);
                });
                set_bag_state(world, actor, STATE_HOLDING);
            }
        }
        STATE_HOLDING => run_effect(world, actor),
        STATE_FADING => {
            run_effect(world, actor);
            let effect = world.detach_magic_effect(actor, EFFECT_BLOCK);
            let faded = effect.intensity() < REMOVAL_INTENSITY;
            world.attach_magic_effect(actor, EFFECT_BLOCK, effect);
            if faded {
                world.framework_mut().mark_for_deletion(actor);
            }
        }
        _ => {}
    }
}

/// F28. Draws the bag's effect.
///
/// # Panics
///
/// If the bag has no effect.
#[doc(alias = "func_808003D4_chjujubagfx")]
pub fn bag_draw<W: BagBounds>(world: &mut W, actor: ActorIndex, gfx: &mut DisplayList) {
    world
        .magic_effect_mut(actor, EFFECT_BLOCK)
        .expect("the spell bag has its effect");
    with_magic_effect(world, actor, EFFECT_BLOCK, |world, effect| {
        draw_magic_effect(world, effect, gfx);
    });
}

/// F29. Spawns the spell bag at the main player (the deferred call of [`spawn_spell_bag_effect`];
/// the call carries no words).
#[doc(alias = "chjujubagfx_entrypoint_1")]
pub fn spawn_spell_bag<W: BagBounds>(world: &mut W, _words: &[u32]) {
    let position = world.main_player_position();
    let _ = world.spawn_actor(SPELL_BAG, &position, 0);
}

/// F30. Queues the spawn of the spell bag for the next flush of the deferred calls.
#[doc(alias = "chjujubagfx_entrypoint_2")]
pub fn spawn_spell_bag_effect<W: BagBounds>(world: &mut W) {
    let hook: DeferredHook<W> = spawn_spell_bag::<W>;
    world.deferred_mut().push(hook, &[]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::subsystems::effects::mumbo_magic::effect::{MagicEffect, MagicMode, MagicSparkle};
    use crate::subsystems::effects::mumbo_magic::test_world::{ACTOR, TestWorld};

    /// A bag in state 2 with a finished-ready effect of ten sparkles in block 1.
    fn bag_in(state: i32) -> TestWorld {
        let mut world = TestWorld::new();
        let actor = world.framework.actors.get_mut(ACTOR);
        actor.territory.set_kind_state(state as u32);
        actor.position = Vec3::new(5.0, 6.0, 7.0);
        let mut effect = MagicEffect::with_sparkles(10);
        for sparkle in &mut effect.sparkles {
            *sparkle = MagicSparkle {
                fade: 1.0,
                period: 1.0,
                ..MagicSparkle::default()
            };
        }
        effect.scale = 1.0;
        effect.duration = 1.0;
        effect.time_left = 1.0;
        world.blocks.insert((0, EFFECT_BLOCK), effect);
        world
    }

    fn effect_of(world: &TestWorld) -> &MagicEffect {
        &world.blocks[&(0, EFFECT_BLOCK)]
    }

    #[test]
    fn the_descriptor_has_the_bags_id_and_hooks() {
        let info = spell_bag_info::<TestWorld>();
        assert_eq!(info.actor_id, SPELL_BAG);
        assert!(info.update.is_some() && info.draw.is_some());
        assert!(info.on_remove.is_some() && info.first_update.is_some());
        assert!(
            info.alternative_update.is_none(),
            "the generic hooks are the registration's"
        );
    }

    #[test]
    fn the_first_update_follows_the_npc_and_starts_the_casting_state() {
        let mut world = TestWorld::new();
        world.framework.actors.get_mut(ACTOR).lifecycle.0 = u32::MAX;
        bag_first_update(&mut world, ACTOR);
        assert_eq!(
            world.calls(),
            [
                "transformation",
                "nearest",
                "start_state",
                "allocate",
                "fetch",
                "fetch"
            ]
        );
        assert_eq!(world.log[1], "nearest(400)");
        let actor = world.framework.actors.get(ACTOR);
        assert_eq!(actor.partner, Some(MarkerId(7)));
        assert_eq!(actor.lifecycle.0, !(1_u32 << 20), "the following is on");
        assert_eq!(actor.territory.kind_state(), 2);
        let effect = effect_of(&world);
        assert_eq!(effect.sparkles.len(), 10);
        assert_eq!(
            (effect.sprite, effect.scale, effect.intensity),
            (0x9E4, 0.15, 0.0)
        );
        assert_eq!(
            (effect.mode, effect.duration, effect.music_mode),
            (MagicMode::FadeIn, 0.5, 0)
        );
        assert_eq!(effect.fade_sum, 10.0, "every sparkle starts full");
        assert!(
            effect
                .sparkles
                .iter()
                .all(|s| (0.0..360.0).contains(&s.elevation))
        );
    }

    #[test]
    fn the_first_update_of_mumbo_sits_at_the_players_anchor() {
        let mut world = TestWorld::new();
        world.transformation = 0xD;
        world.player = Vec3::new(8.0, 9.0, 10.0);
        bag_first_update(&mut world, ACTOR);
        assert_eq!(
            world.calls()[..3],
            ["transformation", "anchor", "start_state"]
        );
        assert_eq!(world.log[1], "anchor(1)");
        assert_eq!(
            world.framework.actors.get(ACTOR).position,
            Vec3::new(8.0, 9.0, 10.0)
        );
        assert_eq!(world.framework.actors.get(ACTOR).partner, None);
    }

    #[test]
    #[should_panic(expected = "no Mumbo NPC for the spell bag")]
    fn the_first_update_without_a_mumbo_npc_is_a_stop() {
        let mut world = TestWorld::new();
        world.nearest = None;
        bag_first_update(&mut world, ACTOR);
    }

    #[test]
    fn the_cue_starts_the_fade_out_and_stops_the_following() {
        let mut world = bag_in(3);
        world.flags.push(0x9F3);
        world.framework.actors.get_mut(ACTOR).partner = Some(MarkerId(7));
        bag_update(&mut world, ACTOR);
        assert_eq!(
            world.calls()[..5],
            ["fetch", "flag", "start_state", "clear_flag", "fetch"]
        );
        let actor = world.framework.actors.get(ACTOR);
        assert_eq!(actor.territory.kind_state(), 4);
        assert!(actor.lifecycle.0 & (1 << 20) != 0);
        assert!(
            !world.calls().contains(&"npc_bag_point"),
            "the following has stopped"
        );
        assert!(world.flags.is_empty(), "the cue is cleared");
        assert_eq!(effect_of(&world).mode, MagicMode::FadeOut);
    }

    #[test]
    fn an_update_follows_the_npc_or_the_player() {
        let mut world = bag_in(3);
        world.framework.actors.get_mut(ACTOR).partner = Some(MarkerId(7));
        bag_update(&mut world, ACTOR);
        let calls = world.calls();
        assert_eq!(
            calls[..5],
            [
                "fetch",
                "flag",
                "transformation",
                "actor_of_marker",
                "npc_bag_point"
            ]
        );
        // The sphere is drawn around the point the NPC gave.
        assert_eq!(
            world.framework.actors.get(ACTOR).position,
            Vec3::new(10.0, 20.0, 30.0)
        );

        let mut mumbo = bag_in(3);
        mumbo.transformation = 0xD;
        mumbo.player = Vec3::new(1.0, 1.0, 1.0);
        bag_update(&mut mumbo, ACTOR);
        assert_eq!(
            mumbo.calls()[..4],
            ["fetch", "flag", "transformation", "anchor"]
        );
        assert_eq!(
            mumbo.framework.actors.get(ACTOR).position,
            Vec3::new(1.0, 1.0, 1.0)
        );

        let mut lonely = bag_in(3);
        bag_update(&mut lonely, ACTOR);
        assert_eq!(lonely.calls()[..3], ["fetch", "flag", "transformation"]);
        assert!(
            !lonely.calls().contains(&"npc_bag_point"),
            "no target: no move"
        );
    }

    #[test]
    fn the_casting_state_becomes_steady_when_the_time_is_exactly_0() {
        let mut world = bag_in(2);
        world.framework.actors.get_mut(ACTOR).lifecycle.0 |= 1 << 20;
        // The frame's half second takes the time left of 0.5 to exactly 0.
        world.blocks.get_mut(&(0, EFFECT_BLOCK)).unwrap().time_left = 0.5;
        bag_update(&mut world, ACTOR);
        assert_eq!(world.framework.actors.get(ACTOR).territory.kind_state(), 3);
        let effect = effect_of(&world);
        assert_eq!(
            (effect.mode, effect.duration, effect.time_left),
            (MagicMode::Steady, 10.0, 10.0)
        );
        assert!(
            world.calls().ends_with(&["start_state"]),
            "the holding state is started last"
        );
    }

    #[test]
    fn a_time_not_exactly_0_keeps_the_casting_state() {
        let mut world = bag_in(2);
        world.framework.actors.get_mut(ACTOR).lifecycle.0 |= 1 << 20;
        world.blocks.get_mut(&(0, EFFECT_BLOCK)).unwrap().time_left = 0.75;
        bag_update(&mut world, ACTOR);
        assert_eq!(world.framework.actors.get(ACTOR).territory.kind_state(), 2);
        assert_eq!(effect_of(&world).time_left, 0.25);
    }

    #[test]
    fn the_fading_bag_is_removed_below_an_intensity_of_0_05() {
        for (duration, removed) in [(1.0, false), (19.0, false), (25.0, true)] {
            let mut world = bag_in(4);
            world.framework.actors.get_mut(ACTOR).lifecycle.0 |= 1 << 20;
            let effect = world.blocks.get_mut(&(0, EFFECT_BLOCK)).unwrap();
            effect.mode = MagicMode::FadeOut;
            effect.time_left = 1.0;
            effect.duration = duration;
            bag_update(&mut world, ACTOR);
            let marked = world.framework.actors.get(ACTOR).lifecycle.pending_delete();
            assert_eq!(marked, removed, "duration {duration}");
        }
    }

    #[test]
    fn the_effect_runs_on_ten_sparkles_around_the_bag() {
        let mut world = bag_in(3);
        world.framework.actors.get_mut(ACTOR).lifecycle.0 |= 1 << 20;
        let mut count = 0;
        bag_update(&mut world, ACTOR);
        let effect = effect_of(&world);
        for sparkle in &effect.sparkles {
            count += 1;
            assert_ne!(sparkle.position, Vec3::ZERO);
        }
        assert_eq!(count, 10);
        assert_eq!(
            effect.position,
            Vec3::new(0.0, -2.0, 0.0),
            "the offset is the bag's vector"
        );
    }

    #[test]
    fn removal_frees_the_effect_only_if_there_is_one() {
        let mut world = bag_in(3);
        bag_on_remove(&mut world, ACTOR);
        assert_eq!(world.log, ["fetch(1)", "fetch(1)", "free(1)"]);
        assert!(world.blocks.is_empty());
        let mut bare = TestWorld::new();
        bag_on_remove(&mut bare, ACTOR);
        assert_eq!(bare.log, ["fetch(1)"]);
    }

    #[test]
    fn the_draw_draws_the_effect() {
        let mut world = bag_in(3);
        bag_draw(&mut world, ACTOR, &mut DisplayList::default());
        assert_eq!(world.calls()[..3], ["fetch", "sprite", "combine"]);
        assert!(effect_of(&world).drawn);
    }

    #[test]
    fn the_spawn_puts_the_bag_at_the_player_and_the_queue_takes_the_call() {
        let mut world = TestWorld::new();
        world.player = Vec3::new(3.0, 4.0, 5.0);
        spawn_spell_bag(&mut world, &[]);
        assert_eq!(world.spawned, [(SPELL_BAG, Vec3::new(3.0, 4.0, 5.0), 0)]);
        spawn_spell_bag_effect(&mut world);
        assert!(world.spawned.len() == 1, "the call waits for the flush");
    }
}
