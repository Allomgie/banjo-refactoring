//! What the walker and the flyer (`su/coaster.c`, `su/coaster/fly.c`) share word for word: the
//! remove and draw hooks, the handling of the expression, the answer to the look-angles message
//! and the health core of their hit handlers (`su/coaster/hit.c`, the flyer's handler); and the
//! ring of particles three members of the walker stomp out of the ground ([`emit_ground_ring`]).
//!
//! The shared functions reach the rest of the game through [`AiServices`]: one method per callee
//! whose item lies outside [`ActorWorld`] (rule 19a), with the item's name and signature or those
//! of the trait that already has it.

use bt_core::math::vec3::{ShortVec3, Vec3, add_assign, add_assign_xz_direction, set_xz_direction};
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::expression::ExpressionBlock;
use bt_game_core::actors::framework::handlers::HitMatch;
use bt_game_core::actors::framework::markers::{MarkerId, prop_position};
use bt_game_core::actors::framework::props::NodePropRef;
use bt_game_core::actors::framework::world::{ActorWorld, ParticleScriptRef, SoundScriptRef};
use bt_game_core::actors::player::PlayerSlot;
use bt_game_core::world::spatial::nearest_prop::PropFilter;
use bt_render::gfx::display_list::DisplayList;
use bt_render::particles::manager::EmitterId;

use super::WalkerServices;
use crate::state::ContentWorld;

/// The data block the expression lives in (the framework's expression slot).
pub const EXPRESSION_SLOT: usize = 1;
/// The marker kind of the fire egg: a hit by it on the third counter sets the victim on fire.
pub const FIRE_EGG_KIND: u32 = 0x26D;
/// The marker kind of the ice egg: a hit by it on the second counter freezes the victim.
pub const ICE_EGG_KIND: u32 = 0x26E;
/// What a health counter is set to when the counter above it is spent.
pub const REFILLED_COUNTER: u8 = 0x63;
/// Bit 19 of the actor's collision filter: an AI drives the actor (set and cleared by the walker
/// and the flyer as a controller takes them over or lets go).
pub const AI_DRIVEN: u32 = 1 << 19;

/// T3. What the hit handlers of the walker and the flyer read of a hit first: the reward, the
/// damage and the health counter of the hit table's row (O5: the counter indexes the health as it
/// comes; the port panics above 2, where the original writes beside the field).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HitFacts {
    /// The reward of a hit that beats the actor.
    pub reward: i32,
    /// The damage.
    pub damage: i32,
    /// The health counter the hit lowers.
    pub counter: i32,
}

/// What the walker and the flyer reach outside the actor array: one method per callee, with the
/// original's name and the port item (and its bound) in its documentation.
pub trait AiServices: ActorWorld + ContentWorld {
    /// Draws the actor's model the standard way (`func_80101870`; `model_draw::set_standard_draw`,
    /// `DrawWorld + ManagerWorld`).
    fn set_standard_draw(&mut self, actor: ActorIndex, list: &mut DisplayList);

    /// One frame of the actor's expression (`suexpression_entrypoint_10`;
    /// `expression::update_expression`, `ExpressionWorld + ModelWorld + EngineWorld + DialogWorld
    /// + PlayerWorld`).
    fn update_expression(&mut self, actor: ActorIndex, target: Option<&Vec3>);

    /// Makes the actor's expression block for a model in a slot (`suexpression_entrypoint_7`;
    /// `Actor::acquire_expression`, which needs `ExpressionWorld`'s tables).
    fn acquire_expression(&mut self, actor: ActorIndex, slot: usize, model: i16);

    /// The capacity of a model's list of bone overrides, 0 for a model without a row
    /// (`suexpression_entrypoint_1`; `ExpressionModels::override_capacity`, `ExpressionWorld`).
    fn override_capacity(&mut self, model: u8) -> u32;

    /// The reward of a hit (`glhittableDll_entrypoint_10`; `CombatWorld::hit_reward`).
    fn hit_reward(&mut self, hit: HitMatch) -> i32;

    /// The knock back of a hit (`glhittableDll_entrypoint_7`; `CombatWorld::hit_knock_back`).
    fn hit_knock_back(&mut self, hit: HitMatch) -> i32;

    /// The damage of a hit (`glhittableDll_entrypoint_9`; `CombatWorld::hit_damage`).
    fn hit_damage(&mut self, hit: HitMatch) -> i32;

    /// The health counter a hit works on (`glhittableDll_entrypoint_6`;
    /// `CombatWorld::hit_health_counter`).
    fn hit_health_counter(&mut self, hit: HitMatch) -> i32;

    /// The damage a hit does to a player (`glhittableDll_entrypoint_8`;
    /// `CombatWorld::hit_player_damage`).
    fn hit_player_damage(&mut self, hit: HitMatch) -> i32;

    /// Whether a player can deal hits (`func_800F70EC`; `HitWorld::can_attack`).
    fn can_attack(&mut self, player: PlayerSlot) -> bool;

    /// Whether a player's attack counts (`func_800F6C1C`; `HitWorld::attack_counts`).
    fn attack_counts(&mut self, player: PlayerSlot) -> bool;

    /// Sparks at the actor, from the attacker (`func_80109600`; `HitWorld::spawn_hit_sparks`).
    fn spawn_hit_sparks(&mut self, actor: ActorIndex, attacker: Option<MarkerId>);

    /// Sets the victim on fire (`chflamer_entrypoint_1`; `HitWorld::set_on_fire`).
    fn set_on_fire(&mut self, victim: ActorIndex, source: Option<MarkerId>);

    /// Freezes the actor at a point (`chfreezy_entrypoint_1`; `HitWorld::freeze_actor`).
    fn freeze_actor(&mut self, actor: ActorIndex, point: &ShortVec3);

    /// Whether a node prop is a point a reward may drop at (`func_80108EF4`;
    /// `combat::is_drop_point`, `HitWorld`).
    fn is_drop_point(&mut self, prop: NodePropRef, argument: i32) -> bool;

    /// Sets the filter of the node search and its argument (`func_800EB860`;
    /// `HitWorld::set_prop_filter`).
    fn set_prop_filter(&mut self, filter: PropFilter<Self>, argument: i32);

    /// Clears the filter of the node search (`func_800EB874`; `HitWorld::clear_prop_filter`).
    fn clear_prop_filter(&mut self);

    /// The radius of a marker's prop (`func_800EC708`; `HitWorld::marker_radius`).
    fn marker_radius(&mut self, marker: MarkerId) -> f32;

    /// Queues the spawn of a reward through the bounce (`chbaddiesetup_entrypoint_5` with
    /// `chbaddiesetup_entrypoint_10`; `HitWorld::queue_reward_spawn`).
    fn queue_reward_spawn(&mut self, words: [u32; 5]);

    /// Whether a beaten actor drops its reward (`func_8010A430`; `CombatWorld::drops_reward`).
    fn drops_reward(&mut self, actor: ActorIndex) -> bool;

    /// Plays a script in a category's channel (`func_8010D930`; `HitWorld::play_in_channel`).
    fn play_in_channel(
        &mut self,
        category: usize,
        pan_mode: i32,
        position: &Vec3,
        script: SoundScriptRef,
    );

    /// Rumbles the controller of the player near the actor (`subaddiejoy_entrypoint_10`;
    /// `HitWorld::rumble`).
    fn rumble(&mut self, actor: ActorIndex, intensity: f32, duration: f32);

    /// The main player (`func_800F54E4`; `Players::main`, `PlayerWorld`).
    fn main_player(&mut self) -> PlayerSlot;

    /// A player's yaw, in degrees (`func_800F5F24`; `Yaw::get`, `PlayerWorld`).
    fn yaw_of(&mut self, player: PlayerSlot) -> f32;
}

/// The remove hook of the walker and the flyer: gives the expression back.
#[doc(alias = "sucoaster_entrypoint_1")]
#[doc(alias = "sucoasterfly_entrypoint_2")]
pub fn on_remove<W: AiServices>(world: &mut W, actor: ActorIndex) {
    release_expression(world, actor);
}

/// The draw hook of the walker and the flyer: the standard draw.
#[doc(alias = "sucoaster_entrypoint_20")]
#[doc(alias = "sucoasterfly_entrypoint_6")]
pub fn draw<W: AiServices>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    world.set_standard_draw(actor, list);
}

/// Gives the expression back if the actor has one.
#[doc(alias = "func_80802728_sucoaster")]
#[doc(alias = "func_80802128_sucoasterfly")]
pub fn release_expression<W: AiServices>(world: &mut W, actor: ActorIndex) {
    let actor = world.actors_mut().get_mut(actor);
    if actor.local_data(EXPRESSION_SLOT).is_some() {
        actor.release_expression(EXPRESSION_SLOT);
    }
}

/// Keeps the expression from looking at the player in this frame, if the actor has one.
#[doc(alias = "sucoaster_entrypoint_19")]
#[doc(alias = "func_8080215C_sucoasterfly")]
pub fn hold_gaze<W: AiServices>(world: &mut W, actor: ActorIndex) {
    if let Some(mut block) = expression_block(world, actor) {
        block.set_look_pause(1);
    }
}

/// The expression block in [`EXPRESSION_SLOT`], if the actor has one.
fn expression_block<W: ActorWorld>(
    world: &mut W,
    actor: ActorIndex,
) -> Option<ExpressionBlock<'_>> {
    world
        .actors_mut()
        .get_mut(actor)
        .local_data_mut(EXPRESSION_SLOT)
        .map(ExpressionBlock::new)
}

/// Makes the expression of a model in [`EXPRESSION_SLOT`] with its look limits and range: the
/// part of the two `acquire_expression` of the walker and the flyer that is the same (they differ
/// in the three numbers).
pub fn acquire_expression_with<W: AiServices>(
    world: &mut W,
    actor: ActorIndex,
    model: i16,
    yaw_limit: f32,
    pitch_limit: f32,
    range: u32,
) {
    world.acquire_expression(actor, EXPRESSION_SLOT, model);
    let mut block = expression_block(world, actor).expect("the expression was just made");
    block.set_look_limits(yaw_limit, pitch_limit);
    block.set_range(range);
}

/// The answer to the look-angles message of the walker and the flyer: 0 without an expression;
/// else 1 and the vector register holds the head's pitch, its yaw and 0.
pub fn answer_look_angles<W: AiServices>(world: &mut W, actor: ActorIndex) -> i32 {
    let Some(block) = expression_block(world, actor) else {
        return 0;
    };
    let (yaw, pitch) = block.look_angles();
    world
        .framework_mut()
        .replies
        .set_vector(&Vec3::new(pitch, yaw, 0.0));
    1
}

/// The marker of an actor.
pub(crate) fn marker_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> MarkerId {
    world
        .actors()
        .get(actor)
        .marker
        .expect("an actor that is hit has a marker")
}

/// Whether a hit counts at all: an actor's always; a player's when the player can deal hits and
/// the attack counts, or else when the hit does a player no damage.
pub fn hit_counts<W: AiServices>(world: &mut W, attacker: MarkerId, hit: HitMatch) -> bool {
    let marker = world.framework().markers.get(attacker);
    if marker.packed.kind() != 0 {
        return true;
    }
    let player = marker.player();
    (world.can_attack(player) && world.attack_counts(player)) || world.hit_player_damage(hit) == 0
}

/// Lowers a health counter by a loss, not below 0 (stored as a byte: a negative loss raises it
/// and the byte wraps).
///
/// # Panics
///
/// For a counter outside 0 to 2 (the original writes beside the counters).
pub fn lower_health<W: ActorWorld>(world: &mut W, actor: ActorIndex, counter: i32, loss: i32) {
    let health = &mut world.actors_mut().get_mut(actor).health[counter_index(counter)];
    *health = i32::from(*health).wrapping_sub(loss).max(0) as u8;
}

/// The index of a health counter.
fn counter_index(counter: i32) -> usize {
    usize::try_from(counter).expect("a health counter of 0 to 2")
}

/// After a loss: `None` while the first counter still holds. Otherwise the counter whose
/// reaction follows: the one below a counter that still holds, else the counter itself; that
/// counter is refilled to [`REFILLED_COUNTER`] unless it is the last.
///
/// # Panics
///
/// As [`lower_health`].
pub fn settle_counters<W: ActorWorld>(
    world: &mut W,
    actor: ActorIndex,
    counter: i32,
) -> Option<i32> {
    let health = &mut world.actors_mut().get_mut(actor).health;
    let holds = health[counter_index(counter)] != 0;
    if holds && counter == 0 {
        return None;
    }
    let counter = if holds { counter - 1 } else { counter };
    if counter != 2 {
        health[counter_index(counter)] = REFILLED_COUNTER;
    }
    Some(counter)
}

/// What a hit that shows does: on the third counter sparks, and fire for the fire egg; on the
/// second sparks, and ice at the attacker's position for the ice egg; nothing on the first.
pub fn show_hit<W: AiServices>(world: &mut W, actor: ActorIndex, attacker: MarkerId, counter: i32) {
    let kind = world.framework().markers.get(attacker).packed.kind();
    match counter {
        2 => {
            world.spawn_hit_sparks(actor, Some(attacker));
            if kind == FIRE_EGG_KIND {
                world.set_on_fire(actor, Some(attacker));
            }
        }
        1 => {
            world.spawn_hit_sparks(actor, Some(attacker));
            if kind == ICE_EGG_KIND {
                let point = prop_position(world, attacker);
                world.freeze_actor(actor, &point);
            }
        }
        _ => {}
    }
}

/// The filter of the node search while a reward is dropped.
fn drop_point<W: AiServices>(world: &mut W, prop: NodePropRef, argument: i32) -> bool {
    world.is_drop_point(prop, argument)
}

/// Queues the reward of a beaten enemy above it, facing as the main player does: the reward's id
/// is `reward + 2`, its height the actor's plus the radius of `marker`'s prop.
pub fn drop_reward<W: AiServices>(world: &mut W, actor: ActorIndex, marker: MarkerId, reward: i32) {
    let main = world.main_player();
    let yaw = world.yaw_of(main);
    world.set_prop_filter(drop_point::<W>, actor.0 as i32);
    let position = world.actors().get(actor).position;
    let height = position.y + world.marker_radius(marker);
    world.queue_reward_spawn([
        reward.wrapping_add(2) as u32,
        position.x.to_bits(),
        height.to_bits(),
        position.z.to_bits(),
        yaw.to_bits(),
    ]);
    world.clear_prop_filter();
}

/// The sound of a hit that showed, in channel category 1 (panned when the actor's sounds are
/// positional), and the rumble of the nearby player.
pub fn play_hit_sound<W: AiServices>(world: &mut W, actor: ActorIndex, sound: SoundScriptRef) {
    let body = world.actors().get(actor);
    let pan_mode = i32::from(body.territory.sounds_are_positional());
    let position = body.position;
    world.play_in_channel(1, pan_mode, &position, sound);
    world.rumble(actor, 1.0, 0.25);
}

/// The actor of a marker (`func_80106790`).
pub(crate) fn actor_of<W: ActorWorld>(world: &W, marker: MarkerId) -> ActorIndex {
    let framework = world.framework();
    framework.actors.of_marker(&framework.markers, marker)
}

// ---- the ground ring ----

/// What a member that stomps a ring of particles reaches besides the walker's services.
pub trait GroundRingServices: WalkerServices {
    /// A new emitter with room for some particles (`func_800B53A4`; `EmitterManager::add`,
    /// `ParticleWorld`).
    fn add_emitter(&mut self, capacity: i32) -> EmitterId;
}

/// T1. Where the ring of a stomp is: how far in front of the actor its centre is (for a scale of
/// 1), how far below the centre the particles aim, and its radius.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GroundRing {
    /// The distance of the centre, times the actor's scale.
    pub distance: f32,
    /// How far below the centre the particles aim.
    pub drop: f32,
    /// The radius, whatever the scale.
    pub radius: f32,
}

/// C16. A ring of `count` particles in front of the actor, evenly spaced, each running `script`
/// towards the ring's centre: the statements the goblin, the fairground worker and the ground
/// minion each write out (they differ in the numbers only).
pub fn emit_ground_ring<W: GroundRingServices>(
    world: &mut W,
    actor: ActorIndex,
    count: i32,
    ring: &GroundRing,
    particle_scale: f32,
    script: ParticleScriptRef,
) {
    let body = world.actors().get(actor);
    let mut centre = body.position;
    add_assign_xz_direction(&mut centre, body.rotation.y, body.scale * ring.distance);
    let target = Vec3::new(centre.x, centre.y - ring.drop, centre.z);
    let emitter = world.add_emitter(count);
    for index in 0..count {
        let mut point = Vec3::default();
        set_xz_direction(
            &mut point,
            index as f32 * (360.0 / count as f32),
            ring.radius,
        );
        add_assign(&mut point, &centre);
        world.run_particle_script(emitter, Some(&point), Some(&target), particle_scale, script);
    }
}
