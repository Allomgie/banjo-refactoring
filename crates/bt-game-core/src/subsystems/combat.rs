//! Damage rules between actors (`core2/1EE27C0.c`, the hit's last step; wave 4d's unit `l9/combat`).
//!
//! `subsystems::combat` is the hit's last step: the three tables of marker handlers that about 180
//! kinds name, the hook that applies a matched hit to an actor (one of three health counters, a
//! knock back through the bounce, burn, freeze and spark reactions, the counters' refill and a
//! reward drop when the last counter runs out), the drop chance by level, and a filter for the
//! drop's prop search. [`hit_table`] is the table those hits come from.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_80108ED0`, `func_80108EDC`, `func_80108EE8` | [`damageable_handlers`], [`damageable_handlers_asking`], [`contact_only_handlers`] |
//! | `func_80108EF4` | [`is_drop_point`] |
//! | `func_80108F08` | [`apply_hit`] |
//! | `func_8010A430` | [`drops_reward`] |
//!
//! The TU's other functions belong to other units of the group (`homing`, `freeze`, the hit
//! sparks of `subsystems::effects`); the TUs this module receives are listed under
//! `bt_game::subsystems::combat` in `docs/TU_MAP.md` and `docs/TU_MAP_OVERLAYS.md`.
//!
//! **State.** [`Combat`] is the root state: the hit table ([`hit_table::HitTable`]) and the sound
//! script `D_8012460C`, which the hit's sound plays (initialised data of this TU: a place in the
//! table of sound data the world loads, as every [`SoundScriptRef`]; the loader hands it over).
//! The three handler tables (`D_801245D0`, `D_801245E4`, `D_801245F8`) are code: tables of the hooks
//! of this module and of stage F's senders ([`MarkerHandlers`]), registered under the numbers
//! [`HandlersRef::DAMAGEABLE`], [`HandlersRef::DAMAGEABLE_ASKING`] and [`HandlersRef::CONTACT_ONLY`].
//!
//! **Calls into the rest of the game** go through [`HitWorld`], one method per original callee.
//! Calls into code that is on main as a pure function (the yaw between two points, the conversions
//! between whole and floating coordinates) are made directly.
//!
//! **Glitch candidates** (`docs/DEVIATIONS.md`): a hit with no attacker reads through a NULL
//! pointer (Q-5b1-14: only `func_80109C20`, which has no caller, passes none; [`apply_hit`]
//! panics); a hit whose health counter is 3 reads and writes the byte after the three counters (G3,
//! unreachable with the supported ROM: no cell of the table has counter 3; [`apply_hit`] panics).
//! The counter-0 rule turns a damage of 0 or less into 1, but the field is unsigned, so only 0 reaches
//! it (G4: faithful dead code for "less").

pub mod freeze;
pub mod hit_table;
pub mod homing;

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::flags::LifecycleFlags;
use crate::actors::framework::handlers::{
    ContactSlot, MarkerHandlers, ask_accepts_hit, report_shot, report_strike, report_touch,
};
use crate::actors::framework::kind::{ActorId, KindFlag, KindFlags};
use crate::actors::framework::markers::{HandlersRef, Marker, MarkerId};
use crate::actors::framework::props::NodePropRef;
use crate::actors::framework::world::{ActorWorld, SoundScriptRef};
use crate::actors::player::PlayerSlot;
use crate::subsystems::combat::hit_table::{HitMatch, HitTable, HitTableWorld};
use crate::world::manager::ManagerState;
use crate::world::spatial::nearest_prop::PropFilter;
use bt_core::math::angle::yaw_between_points;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec3::{self, IntVec3, ShortVec3, Vec3};
use bt_render::model::settings::ModelPointsHandle;

/// S-L9-1. The state of `subsystems::combat`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Combat {
    /// The hit table (T6): `D_8012C030`, `D_80800530` and `D_80802DD4`'s values.
    pub hit_table: HitTable,
    /// The sound script a knocking hit plays (`D_8012460C`, initialised data of
    /// `core2/1EE27C0.c`).
    #[doc(alias = "D_8012460C")]
    pub hit_sound_script: SoundScriptRef,
    /// The ROM references of the freeze (`su/freezy.c`, `ch/freezy.c`; wave 4d's step K-freeze).
    pub freeze: freeze::FreezeScripts,
}

/// S-L9-1. The accessors of [`Combat`] (the world's state trait for this subsystem).
pub trait CombatState {
    /// The state of `subsystems::combat`, to read.
    fn combat(&self) -> &Combat;
    /// The state of `subsystems::combat`, to change.
    fn combat_mut(&mut self) -> &mut Combat;
}

/// Up-calls into `subsystems::combat` (4d's F17, group L9, which completes the trait with
/// `apply_hit` and the hit table's methods).
pub trait CombatWorld {
    /// Matches an attacker and a target against the hit table and sends the
    /// hit to both markers; `false` without a row (`_glhittableDll_entrypoint_1`;
    /// the plan of L9 names it `resolve_hit`). The attacker is `None` where the
    /// original passes NULL (`func_80109C20`, which has no caller in the game).
    /// `g2/collision_volumes.md` F17 to F20, step `rest_collision_volumes`,
    /// D-4b-5; owner: 4d L9.
    fn resolve_hit(&mut self, attacker: Option<MarkerId>, target: MarkerId) -> bool;

    // -- Wave 4d's step 4d-0 (INTERFACE 5.2.1): the methods 4d adds, each required; the owner's plan names the rest (R-up).
    /// `func_80108F08`. Applies a matched hit to an actor: the health counter, the knock back, the reactions, the drop (4a §15).
    fn apply_hit(
        &mut self,
        victim: crate::actors::framework::markers::MarkerId,
        attacker: crate::actors::framework::markers::MarkerId,
        hit: crate::subsystems::combat::hit_table::HitMatch,
    );
    /// `_glhittableDll_entrypoint_0`. Builds the index from a marker's kind to its row of the hit table.
    fn init_hit_table(&mut self);
    /// `_glhittableDll_entrypoint_4`. The first rule of the target's row that matches the attacker.
    fn match_hit(
        &mut self,
        attacker: crate::actors::framework::markers::MarkerId,
        target: crate::actors::framework::markers::MarkerId,
    ) -> crate::subsystems::combat::hit_table::HitMatch;
    /// `_glhittableDll_entrypoint_3`. The same with a match the caller has.
    fn resolve_matched_hit(
        &mut self,
        attacker: crate::actors::framework::markers::MarkerId,
        target: crate::actors::framework::markers::MarkerId,
        hit: crate::subsystems::combat::hit_table::HitMatch,
    ) -> bool;
    /// `_glhittableDll_entrypoint_5`. The player's response to a hit, with the row's default (L9's name; P2-116).
    fn hit_player_response(&mut self, hit: crate::subsystems::combat::hit_table::HitMatch) -> i32;
    /// `_glhittableDll_entrypoint_6`. The health counter a hit works on (0 to 2).
    fn hit_health_counter(&mut self, hit: crate::subsystems::combat::hit_table::HitMatch) -> i32;
    /// `_glhittableDll_entrypoint_7`. A hit's knock back (5b-1's addition; P2-116).
    fn hit_knock_back(&mut self, hit: crate::subsystems::combat::hit_table::HitMatch) -> i32;
    /// `_glhittableDll_entrypoint_8`. The damage a hit does to a player (L9's name; P2-116).
    fn hit_player_damage(&mut self, hit: crate::subsystems::combat::hit_table::HitMatch) -> i32;
    /// `_glhittableDll_entrypoint_9`. A hit's damage.
    fn hit_damage(&mut self, hit: crate::subsystems::combat::hit_table::HitMatch) -> i32;
    /// `_glhittableDll_entrypoint_10`. A hit's reward (5b-1's addition; P2-116).
    fn hit_reward(&mut self, hit: crate::subsystems::combat::hit_table::HitMatch) -> i32;
    /// `func_8010A430`. Whether a beaten actor drops its reward (5b-1's addition; P2-116).
    fn drops_reward(&mut self, actor: crate::actors::framework::array::ActorIndex) -> bool;
    /// `_sumissilehome_entrypoint_5`. A frame's search for a target along the projectile's velocity: an actor of the tracked kind in a cone of a length and a radius, or a player in range (the velocity is the holder's state; P2-117).
    fn search_homing_target(
        &mut self,
        projectile: crate::actors::framework::array::ActorIndex,
        homing: &mut crate::subsystems::combat::homing::Homing,
        velocity: &bt_core::math::vec3::Vec3,
        length: f32,
        radius: f32,
    );
    /// `_sumissilehome_entrypoint_6`. Turns the projectile's velocity towards its target, at once or by the turn rate (P2-117).
    fn steer_homing(
        &mut self,
        projectile: crate::actors::framework::array::ActorIndex,
        homing: &mut crate::subsystems::combat::homing::Homing,
        velocity: &mut bt_core::math::vec3::Vec3,
    );
    /// `_sufreezy_entrypoint_4`. Shatters an ice block: sound, pieces, damage around it (P: `pieces`).
    fn shatter_ice_block(
        &mut self,
        block: crate::actors::framework::markers::MarkerId,
        pieces: i32,
    );
}

impl HandlersRef {
    /// The first table of this module (`D_801245D0`, getter `func_80108ED0`): touch, strike and
    /// shot report to the kind; a hit goes to [`apply_hit`]. The number is a place in the registry
    /// (O14), which `bt_game` fills.
    pub const DAMAGEABLE: HandlersRef = HandlersRef(3);
    /// The second table (`D_801245E4`, getter `func_80108EDC`): as the first, and a hit is first
    /// offered to the kind.
    pub const DAMAGEABLE_ASKING: HandlersRef = HandlersRef(4);
    /// The third table (`D_801245F8`, getter `func_80108EE8`): the three contact reports only.
    pub const CONTACT_ONLY: HandlersRef = HandlersRef(5);
}

impl LifecycleFlags {
    /// Bit 25: the actor is knocked back harder (a larger row of the bounce's table; provisional
    /// name, Q-4dL9-7).
    pub fn heavy_knock_back(self) -> bool {
        self.0 & 1 << 25 != 0
    }
}

impl KindFlag {
    /// The damage is the loss (else 100 over it): bit 5 of the second word (provisional name,
    /// Q-4dL9-7).
    pub const PLAIN_LOSS: KindFlag = KindFlag(0x8000_0020);
    /// A hit on counter 2 spawns sparks: bit 25 of the first word.
    pub const SPARKS_ON_COUNTER_2: KindFlag = KindFlag(0x200_0000);
    /// A hit on counter 1 spawns sparks: bit 24 of the first word.
    pub const SPARKS_ON_COUNTER_1: KindFlag = KindFlag(0x100_0000);
    /// The kind burns (`0x80020000`: bit 17 of the second word).
    pub const BURNS: KindFlag = KindFlag(0x8002_0000);
    /// The kind freezes: bit 9 of the first word.
    pub const FREEZES: KindFlag = KindFlag(0x200);
    /// A counter above 0 also moves on at every hit: bit 16 of the first word.
    pub const REFILLS_EVERY_HIT: KindFlag = KindFlag(0x1_0000);
    /// The reward drops at the nearest drop point (`0x81000000`: bit 24 of the second word).
    pub const DROPS_AT_PROP: KindFlag = KindFlag(0x8100_0000);
    /// The reward always drops (bit 15 of the first word; [`drops_reward`]).
    pub const ALWAYS_DROPS: KindFlag = KindFlag(0x8000);
}

/// The id of the node prop that marks a drop point (a literal of the code).
pub const DROP_POINT_ID: u16 = 0x23A;

/// The actor id whose hit sound is the other one (a literal of the code).
const HEAVY_HIT_ACTOR: ActorId = ActorId(0x31E);

/// The kind of the attacker that sets a burnable kind on fire (a marker kind of the code).
const FLAME_ATTACKER_KIND: u32 = 0x26D;

/// The kind of the attacker that freezes a freezable kind (a marker kind of the code).
const FREEZE_ATTACKER_KIND: u32 = 0x26E;

/// The most a counter's refill sets (every counter but the third).
const REFILLED_HEALTH: u8 = 99;

/// What `apply_hit` and `drops_reward` ask of the rest of the game: one method per original
/// callee (R-reach: a stub of the oracle logs each of them).
pub trait HitWorld: HitTableWorld + ManagerState {
    /// `func_80106790`. The actor a marker belongs to.
    fn actor_of_marker(&mut self, marker: MarkerId) -> ActorIndex;
    /// `func_80100368` and `func_80102FA0`'s input: the two flag words of the actor's kind.
    fn kind_flags_of(&mut self, actor: ActorIndex) -> KindFlags;
    /// `func_80102F74`. Whether the actor's kind has a flag.
    fn kind_has(&mut self, actor: ActorIndex, flag: KindFlag) -> bool;
    /// `func_800DC298`. True with a probability (the primary random stream).
    fn random_chance(&mut self, chance: f32) -> bool;
    /// `func_800F70EC` (4c's `not_fully_invulnerable`). Whether the player can attack.
    fn can_attack(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F6C1C` (4c's `state_has_interrupt_hook`). Whether the player's attack counts.
    fn attack_counts(&mut self, player: PlayerSlot) -> bool;
    /// `func_800EC398`. Where a marker's prop is, as floats.
    fn marker_position(&mut self, marker: MarkerId) -> Vec3;
    /// `_chbounce_entrypoint_3`. The yaw of the next thrown bounce.
    fn set_bounce_yaw(&mut self, yaw: f32);
    /// `_chbounce_entrypoint_2`. The bounce's spawn angle.
    fn set_bounce_angle(&mut self, angle: f32);
    /// `_chbounce_entrypoint_5`. The actor bounces as a row of the bounce's table says.
    fn start_bounce(&mut self, row: usize, actor: ActorIndex);
    /// `func_80109600`. Hit sparks at the actor's model centre.
    fn spawn_hit_sparks(&mut self, actor: ActorIndex, attacker: Option<MarkerId>);
    /// `_chflamer_entrypoint_1`. Sets an actor on fire from a burning marker.
    fn set_on_fire(&mut self, victim: ActorIndex, source: Option<MarkerId>);
    /// `func_800EC370`. Where a marker's prop is, in whole units.
    fn marker_short_position(&mut self, marker: MarkerId) -> ShortVec3;
    /// `_chfreezy_entrypoint_1` (unit `freeze`, which is not on main yet). Freezes an actor at a
    /// point.
    fn freeze_actor(&mut self, actor: ActorIndex, point: &ShortVec3);
    /// `func_8010CD28`. The yaw from the actor to the player.
    fn yaw_to_player(&mut self, actor: ActorIndex) -> f32;
    /// `func_800DBEFC`. The point at an index of a marker's point buffer.
    fn model_point(&mut self, points: ModelPointsHandle, index: i32) -> Vec3;
    /// `func_800EB860`. Sets the filter of the node search and its argument.
    fn set_prop_filter(&mut self, filter: PropFilter<Self>, argument: i32)
    where
        Self: Sized;
    /// `func_800EB874`. Clears the filter of the node search.
    fn clear_prop_filter(&mut self);
    /// `func_800EC708`. The radius of a marker's prop.
    fn marker_radius(&mut self, marker: MarkerId) -> f32;
    /// `_gccubesearch_entrypoint_16`. The nearest prop of a kind within a radius of a position:
    /// where it is, in whole units (the original returns the prop and its position through two
    /// out-words).
    fn nearest_prop_position(
        &mut self,
        origin: &IntVec3,
        kind: i32,
        radius: i32,
    ) -> Option<ShortVec3>;
    /// `_chbaddiesetup_entrypoint_5` with `_chbaddiesetup_entrypoint_10` as the hook: queues the
    /// spawn of a rewarded object through the bounce, after the actor loop. The words are the
    /// actor id and the position's and the yaw's floats as their bit patterns.
    fn queue_reward_spawn(&mut self, words: [u32; 5]);
    /// `func_800EB210`. Tells the marker's handlers of a contact.
    fn dispatch_contact_to(&mut self, marker: MarkerId, other: Option<MarkerId>, slot: ContactSlot);
    /// `func_800C4B7C`. Sets the sound that script opcode 33 uses.
    fn set_default_sound(&mut self, sound: u32);
    /// `func_8010D930`. Plays a script in a category's channel: the pan mode, the position, the
    /// script.
    fn play_in_channel(
        &mut self,
        category: usize,
        pan_mode: i32,
        position: &Vec3,
        script: SoundScriptRef,
    );
    /// `_subaddiejoy_entrypoint_10`. Rumbles the pad of the player that drives the actor.
    fn rumble(&mut self, actor: ActorIndex, intensity: f32, duration: f32);
    /// `func_80108EF4`'s read: the id of a node prop (+0x08).
    fn node_prop_id(&mut self, prop: NodePropRef) -> u16;
}

/// F1. The first table of handlers (`D_801245D0`, handed out by `func_80108ED0`): touch, strike and
/// shot report to the kind, and a hit goes to [`apply_hit`].
#[doc(alias = "func_80108ED0")]
#[doc(alias = "D_801245D0")]
pub fn damageable_handlers<W: HitWorld>() -> MarkerHandlers<W> {
    MarkerHandlers {
        contact: [
            Some(report_touch::<W>),
            Some(report_strike::<W>),
            Some(report_shot::<W>),
        ],
        hit: Some(apply_hit::<W>),
        accepts_hit: None,
    }
}

/// F2. The second table (`D_801245E4`, `func_80108EDC`): as the first, and a hit is first offered
/// to the kind ([`ask_accepts_hit`]).
#[doc(alias = "func_80108EDC")]
#[doc(alias = "D_801245E4")]
pub fn damageable_handlers_asking<W: HitWorld>() -> MarkerHandlers<W> {
    MarkerHandlers {
        accepts_hit: Some(ask_accepts_hit::<W>),
        ..damageable_handlers::<W>()
    }
}

/// F3. The third table (`D_801245F8`, `func_80108EE8`): the three contact reports only; no hit
/// hook.
#[doc(alias = "func_80108EE8")]
#[doc(alias = "D_801245F8")]
pub fn contact_only_handlers<W: HitWorld>() -> MarkerHandlers<W> {
    MarkerHandlers {
        hit: None,
        ..damageable_handlers::<W>()
    }
}

/// F4. Whether a node prop is a drop point: its id is [`DROP_POINT_ID`]. The second argument (the
/// victim's actor, which the filter's setter passes) is ignored.
#[doc(alias = "func_80108EF4")]
pub fn is_drop_point<W: HitWorld>(world: &mut W, prop: NodePropRef, _argument: i32) -> bool {
    world.node_prop_id(prop) == DROP_POINT_ID
}

/// F6. Whether a beaten actor drops its reward: always for a kind with
/// [`KindFlag::ALWAYS_DROPS`]; else a chance by the level (one random draw for the eleven levels
/// that have one, 0x0F and 0x10, 0x12 to 0x1A); else `true`.
#[doc(alias = "func_8010A430")]
pub fn drops_reward<W: HitWorld>(world: &mut W, actor: ActorIndex) -> bool {
    if world.kind_has(actor, KindFlag::ALWAYS_DROPS) {
        return true;
    }
    let chance = match world.manager().level.0 {
        0x0F => 0.799_987_8_f32,
        0x10 | 0x1A => 0.899_993_9,
        0x12 => 0.699_996_95,
        0x13 => 1.0,
        0x14 => 0.599_990_84,
        0x15 => 0.5,
        0x16 => 0.399_993_9,
        0x17 => 0.299_987_8,
        0x18 => 0.199_996_95,
        0x19 => 0.099_990_845,
        _ => return true,
    };
    world.random_chance(chance)
}

/// F5, step 1. Whether the hit is ignored: for a player's attacker (marker kind 0), the player
/// cannot attack or its attack does not count (the second is asked only when the first holds), and
/// the hit does damage to a player.
fn hit_is_ignored<W: HitWorld>(world: &mut W, attacker: &Marker, hit: HitMatch) -> bool {
    let (kind, player) = (
        attacker.packed.kind(),
        PlayerSlot(attacker.actor_index().0 as i32),
    );
    if kind != 0 {
        return false;
    }
    let attacks = world.can_attack(player) && world.attack_counts(player);
    !attacks && world.combat().hit_table.player_damage(hit) != 0
}

/// F5, step 3. Takes the loss off a counter and stores it at once: the damage if the kind has
/// [`KindFlag::PLAIN_LOSS`], else 100 over it. Returns whether the counter keeps something.
///
/// # Panics
///
/// "combat: health counter 3" for a counter of 3 (G3: the original reads and writes the byte after
/// the three counters).
fn lose_health<W: ActorWorld>(
    world: &mut W,
    actor: ActorIndex,
    counter: usize,
    damage: i32,
    plain: bool,
) -> bool {
    let loss = if plain { damage } else { 100 / damage };
    let health = &mut world.actors_mut().get_mut(actor).health;
    let Some(slot) = health.get_mut(counter) else {
        panic!("combat: health counter {counter}");
    };
    let left = (i32::from(*slot) - loss).max(0);
    *slot = left as u8;
    left != 0
}

/// F5, step 4. Knocks the actor back from the attacker: the yaw from the attacker to the actor, the
/// bounce's yaw and angle, and the bounce itself (a row by the strength, more for an actor with the
/// heavy knock back).
fn knock_back_from<W: HitWorld>(
    world: &mut W,
    actor: ActorIndex,
    attacker: MarkerId,
    strength: i32,
) {
    let attacker_position = world.marker_position(attacker);
    let actor_data = world.actors().get(actor);
    let (position, heavy) = (actor_data.position, actor_data.lifecycle.heavy_knock_back());
    let yaw = yaw_between_points(&attacker_position, &position);
    world.set_bounce_yaw(yaw);
    world.set_bounce_angle(yaw);
    let row = strength + if heavy { 10 } else { 5 };
    world.start_bounce(row as usize, actor);
}

/// F5, step 5. What the hit shows: sparks by the counter, fire from a flame, ice from a freezing
/// attacker, in this order.
fn show_hit<W: HitWorld>(
    world: &mut W,
    actor: ActorIndex,
    attacker: MarkerId,
    counter: usize,
    flags: KindFlags,
) {
    let sparks = match counter {
        2 => flags.has(KindFlag::SPARKS_ON_COUNTER_2),
        1 => flags.has(KindFlag::SPARKS_ON_COUNTER_1),
        _ => false,
    };
    if sparks {
        world.spawn_hit_sparks(actor, Some(attacker));
    }
    let attacker_kind = world.markers().get(attacker).packed.kind();
    if flags.has(KindFlag::BURNS) && attacker_kind == FLAME_ATTACKER_KIND {
        world.set_on_fire(actor, Some(attacker));
    }
    if flags.has(KindFlag::FREEZES) && attacker_kind == FREEZE_ATTACKER_KIND {
        let point = world.marker_short_position(attacker);
        world.freeze_actor(actor, &point);
    }
}

/// F5, step 7. Drops the reward: from the actor's bone point if its marker has a point buffer and
/// the point is not the origin, else at the nearest drop point if the kind drops at a prop and one
/// is found, else above the actor by its marker's radius. The spawn is queued (after the actor
/// loop), with the yaw to the player turned round.
///
/// # Panics
///
/// If the actor's position or the radius times 4 does not fit an `i32` where the original
/// converts it (O9: the console stops; everything before has been done).
fn drop_reward<W: HitWorld>(
    world: &mut W,
    victim: MarkerId,
    actor: ActorIndex,
    flags: KindFlags,
    reward: i32,
) {
    let yaw = world.yaw_to_player(actor) + 180.0;
    let position = world.actors().get(actor).position;
    let mut whole = IntVec3::default();
    vec3::float_to_int(&mut whole, &position);
    let points = world.markers().get(victim).points;
    let bone_point = points.map(|points| world.model_point(points, 14));
    world.set_prop_filter(is_drop_point::<W>, actor.0 as i32);
    let words = |at: &Vec3| {
        [
            (reward + 2) as u32,
            at.x.to_bits(),
            at.y.to_bits(),
            at.z.to_bits(),
            yaw.to_bits(),
        ]
    };
    let at_bone = bone_point.filter(|at| !(at.x == 0.0 && at.y == 0.0 && at.z == 0.0));
    if let Some(at) = at_bone {
        world.queue_reward_spawn(words(&at));
    } else if let Some(found) = flags
        .has(KindFlag::DROPS_AT_PROP)
        .then(|| {
            let radius = world.marker_radius(victim) * 4.0;
            world.nearest_prop_position(&whole, 3, truncate_to_i32(radius))
        })
        .flatten()
    {
        let mut at = Vec3::default();
        vec3::short_to_float(&mut at, &found);
        world.queue_reward_spawn(words(&at));
    } else {
        let above = position.y + world.marker_radius(victim);
        world.queue_reward_spawn(words(&Vec3::new(position.x, above, position.z)));
    }
    world.clear_prop_filter();
}

/// F5. Applies a matched hit to the victim's actor: one of three health counters takes the damage,
/// the actor is knocked back, shows the hit, and when a counter has run out it is refilled (and the
/// next one reacts); when the last counter runs out the actor drops its reward. The steps run in the
/// original's order, each storing before the next starts (O7).
///
/// # Panics
///
/// Without an attacker (the original reads through NULL: Q-5b1-14); for a health counter of 3
/// (G3); and as `drop_reward`.
#[doc(alias = "func_80108F08")]
pub fn apply_hit<W: HitWorld>(
    world: &mut W,
    victim: MarkerId,
    attacker: Option<MarkerId>,
    hit: HitMatch,
) {
    let attacker =
        attacker.expect("combat: a hit without an attacker (the original reads through NULL)");
    let actor = world.actor_of_marker(victim);
    let (reward, mut knock_back, mut damage, counter) = {
        let table = &world.combat().hit_table;
        (
            table.reward(hit),
            table.knock_back(hit),
            table.damage(hit),
            table.health_counter(hit),
        )
    };
    let flags = world.kind_flags_of(actor);
    let attacker_marker = world.markers().get(attacker).clone();
    if hit_is_ignored(world, &attacker_marker, hit) {
        return;
    }
    let mut counter = counter as usize;
    if counter == 0 {
        if damage == 0 && attacker_marker.packed.kind() != 0 {
            return;
        }
        if damage <= 0 {
            damage = 1;
        }
    }
    if damage != 0
        && lose_health(
            world,
            actor,
            counter,
            damage,
            flags.has(KindFlag::PLAIN_LOSS),
        )
        && damage >= 2
    {
        knock_back /= 2;
    }
    if knock_back != 0 {
        knock_back_from(world, actor, attacker, knock_back);
    }
    if damage == 0 {
        return;
    }
    show_hit(world, actor, attacker, counter, flags);
    let kept = world.actors().get(actor).health[counter];
    if kept == 0 || (counter != 0 && flags.has(KindFlag::REFILLS_EVERY_HIT)) {
        if kept != 0 {
            counter -= 1;
        }
        if counter != 2 {
            world.actors_mut().get_mut(actor).health[counter] = REFILLED_HEALTH;
        }
        if counter == 2 && reward != 0 && drops_reward(world, actor) {
            drop_reward(world, victim, actor, flags, reward);
        }
        world.dispatch_contact_to(victim, Some(attacker), ContactSlot(counter as i32));
    }
    if counter != 0 && knock_back != 0 {
        play_hit_sound(world, actor, flags);
    }
}

/// F5, step 8. The sound and the rumble of a hit that knocks back: the default sound by the actor's
/// id, the script in the first channel category, positional when the actor's sounds are, and a
/// short rumble for a kind that sparks.
fn play_hit_sound<W: HitWorld>(world: &mut W, actor: ActorIndex, flags: KindFlags) {
    let this = world.actors().get(actor);
    let (heavy, positional, position) = (
        this.ids.actor_id() == HEAVY_HIT_ACTOR,
        this.territory.sounds_are_positional(),
        this.position,
    );
    world.set_default_sound(if heavy { 0x41F } else { 0x415 });
    let script = world.combat().hit_sound_script;
    world.play_in_channel(1, i32::from(positional), &position, script);
    if flags.has(KindFlag::SPARKS_ON_COUNTER_2) || flags.has(KindFlag::SPARKS_ON_COUNTER_1) {
        world.rumble(actor, 1.0, 0.25);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::framework::kind::{ActorInfo, KindRef};
    use crate::actors::framework::world::Framework;

    /// A world of one actor, for the steps that read the actor array only.
    struct OneActor {
        framework: Framework,
        actor: ActorIndex,
    }

    impl OneActor {
        fn new(health: [u8; 3]) -> Self {
            let mut framework = Framework::default();
            framework.actors.init();
            let actor = framework.actors.push();
            framework.actors.get_mut(actor).health = health;
            OneActor { framework, actor }
        }

        fn health(&self) -> [u8; 3] {
            self.framework.actors.get(self.actor).health
        }
    }

    impl ActorWorld for OneActor {
        fn framework(&self) -> &Framework {
            &self.framework
        }

        fn framework_mut(&mut self) -> &mut Framework {
            &mut self.framework
        }

        fn kind_info(&mut self, _: KindRef) -> &ActorInfo<Self> {
            unreachable!("the steps under test do not ask for a kind")
        }

        fn kind_of(&mut self, _: ActorId) -> Option<KindRef> {
            unreachable!("the steps under test do not ask for a kind")
        }
    }

    #[test]
    fn a_plain_loss_takes_the_damage_and_stops_at_zero() {
        let mut world = OneActor::new([5, 50, 99]);
        let actor = world.actor;
        assert!(lose_health(&mut world, actor, 0, 3, true));
        assert_eq!(world.health(), [2, 50, 99]);
        assert!(!lose_health(&mut world, actor, 0, 3, true));
        assert_eq!(world.health(), [0, 50, 99]);
    }

    #[test]
    fn a_loss_that_is_not_plain_is_a_hundred_over_the_damage() {
        let mut world = OneActor::new([99, 99, 99]);
        let actor = world.actor;
        assert!(lose_health(&mut world, actor, 1, 4, false));
        assert_eq!(world.health(), [99, 74, 99]);
        assert!(!lose_health(&mut world, actor, 2, 1, false));
        assert_eq!(world.health(), [99, 74, 0]);
    }

    #[test]
    #[should_panic(expected = "combat: health counter 3")]
    fn the_fourth_health_counter_is_not_there() {
        let mut world = OneActor::new([1, 2, 3]);
        let actor = world.actor;
        lose_health(&mut world, actor, 3, 1, true);
    }
}
