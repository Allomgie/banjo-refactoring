//! The collectibles at a map's start and end (`overlays/gc/collectDll.c`, plan `5a/g5/map_setup.md`).
//!
//! The registry ([`registry`](super::registry)) answers what the flags and the records say; this module is the glue
//! around a map. At a map's start it finds the world's ten movable jiggies and resets their slots
//! ([`register_map_collectibles`]); a new game clears the flags of every category ([`clear_all_collectible_flags`]);
//! a map's end forgets the rewards that were spawned and not collected ([`free_map_collectibles`]); a map that is
//! left keeps the movable jiggies that a game flag spawned and the player did not take, and the map that is entered
//! spawns them again ([`store_map_collectibles`], [`restore_map_collectibles`]); and every cube that loads spawns
//! the collectible props it holds ([`set_up_cube_collectibles`]).
//!
//! **Ported:** 15 of the overlay's 16 functions; `gccollectDll_entrypoint_3` is empty and its call is dropped.
//! `gccollectDll_entrypoint_1` and `_2` are one function. The functions run over [`MapSetupServices`], which extends
//! the registry's [`CollectibleServices`] by the few callees the registry does not have; the registry's own
//! functions are called as they are.
//!
//! # Equivalence decisions
//!
//! - **\[D\]** `gccollectDll_entrypoint_0` clears the flags of the items from the category's first to its last
//!   **exclusive**: the original's loop ends at the last number, so the last item of every category keeps its
//!   flags ([`clear_category_flags`]).
//! - **\[E\]** The ten slots of `gccollectDll_entrypoint_4` get a position of zeros, no marker and map 0 by three
//!   calls each; the port assigns the slot's default ([`MovableJiggy`]). The original's argument to the fix-up
//!   (`_gcgamefix_entrypoint_1`, the shuffle's result) is not read by it, so it is not passed
//!   ([`MapSetupServices::award_jinjo_family_jiggies`]).
//! - **\[D\]** `func_808003E0_gccollectDll` counts the jiggies to keep, writes the count and then writes the
//!   records; the test of a slot runs in both passes, as it does in the original, so the services see the same
//!   calls ([`store_movable_jiggies`]). The original sizes its `heap_realloc` in words and its cursor in bytes: the
//!   port appends bytes to the caller's vector and has no size to get wrong (a DEVIATIONS §1 row). The halfword
//!   after the count is padding the original leaves as the heap had it; the port writes zeros.
//! - **\[E\]** `gccollectDll_entrypoint_8` tests that the cube pointer is not NULL; a [`CubeRef`] always names a
//!   cube, so the test has no counterpart. The count of the cube's props and the two ends of its range are one
//!   call ([`MapSetupServices::cube_props_with_placements`]).
//! - **\[E\]** A collectible whose spawn made no actor is a glitch candidate: `func_808005BC_gccollectDll` reads
//!   the actor's marker through it, and the tamper check of `func_80800890_gccollectDll` clears the actor's
//!   collision through it; the port panics there ("collectibles: the spawn made no actor"). Where the original
//!   only tests the actor (the cube's set-up), the port does too.

use super::registry::{
    announce, collected_state, is_spawned, set_spawned, shuffle_jinjo_families, store_current_map,
};
use super::{CollectibleCategory, CollectibleRef, CollectibleServices, ItemKey, MovableJiggy};
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::kind::{ActorId, SpawnArgument};
use crate::actors::framework::props::{NodeKind, NodeProp, NodePropRef};
use crate::world::manager::LevelId;
use crate::world::spatial::CubeRef;
use bt_core::math::vec3::{IntVec3, ShortVec3, Vec3, float_to_short, short_to_float, short_to_int};

/// The only level whose first movable jiggy is fixed: the decomp's comment calls it "SM".
const FIXED_LEVEL: LevelId = LevelId(0x13);
/// The first movable jiggy of [`FIXED_LEVEL`]: one past the registry's ninety jiggies. A map of that level keeps
/// nothing of its jiggies across a map change.
const FIXED_FIRST_JIGGY: u32 = 0x5B;
/// How many movable jiggies a world has: the slots of [`Collectibles`](super::Collectibles).
const SLOTS: u32 = 10;
/// The actor of a movable jiggy (`func_808005BC_gccollectDll` spawns it by this id; the category table of
/// [`MapSetupData`] has the same one).
const JIGGY_ACTOR: ActorId = ActorId(0x21F);
/// The low byte of the reflection word of an unmodified game (`0x01C003FE` for the clean one).
const CLEAN_REFLECTION: u32 = 0xFE;

/// The overlay's initialised data (T50): the rewards no prop places and the actor of each category.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MapSetupData {
    /// `D_80800BE0` to `D_80800C0B`: the eleven (item, category) pairs of the *virtual rewards*: collectibles that
    /// the game gives out by a script and that no prop places. Their jiggies are not stored with a map.
    pub virtual_rewards: [ItemKey; 11],
    /// `D_80800C18`: the actor that is the collectible of each category, 0 for a category without one.
    pub category_actors: [ActorId; 10],
}

impl Default for MapSetupData {
    /// Empty tables: no virtual reward (every pair is item 0 of category 0) and no actor.
    fn default() -> Self {
        MapSetupData {
            virtual_rewards: [ItemKey::default(); 11],
            category_actors: [ActorId(0); 10],
        }
    }
}

impl MapSetupData {
    /// Whether an item is a virtual reward (`func_808002C4_gccollectDll`). The original's last test multiplies the
    /// halfword behind the table by 0 \[D\], so its answer for no match is always 0.
    #[doc(alias = "func_808002C4_gccollectDll")]
    pub fn is_virtual_reward(&self, item: CollectibleRef) -> bool {
        self.virtual_rewards.iter().any(|key| key.matches(item))
    }

    /// The actor that is the collectible of a category.
    ///
    /// # Panics
    ///
    /// "collectibles: category {n} has no actor entry" past the table's ten (the original reads the words behind
    /// it; glitch candidate).
    pub fn category_actor(&self, category: CollectibleCategory) -> ActorId {
        usize::try_from(category.0)
            .ok()
            .and_then(|index| self.category_actors.get(index))
            .copied()
            .unwrap_or_else(|| panic!("collectibles: category {} has no actor entry", category.0))
    }
}

/// What the map set-up asks of the rest of the game, besides what the registry asks ([`CollectibleServices`]): one
/// method per original callee that the oracle replaces by a stub (R-reach). `bt_game` forwards each to the module
/// that holds it.
pub trait MapSetupServices: CollectibleServices {
    /// `D_8012762C`: the level the world is in (state, not a call).
    fn current_level(&self) -> LevelId;
    /// `func_800DB9B0`: whether a cutscene runs.
    fn in_cutscene(&mut self) -> bool;
    /// `_gcgamefix_entrypoint_1`: awards the jiggy of every Jinjo family that is complete and has none
    /// (`subsystems::progress::fixups::award_jinjo_family_jiggies`).
    fn award_jinjo_family_jiggies(&mut self);
    /// `func_80108C90`: spawns an actor by its id at a point of whole units, with a yaw and an argument (the
    /// placement of the prop it comes from, or none).
    fn spawn_actor_with_argument(
        &mut self,
        actor_id: ActorId,
        position: &IntVec3,
        yaw: i32,
        argument: SpawnArgument,
    ) -> Option<ActorIndex>;
    /// `_glreflight_entrypoint_0`: the reflection word, which the anti-tamper checks read.
    fn reflection_value(&mut self) -> u32;
    /// `func_8010A570`: makes an actor uncollidable.
    fn make_uncollidable(&mut self, actor: ActorIndex);
    /// Stores the placement value of an actor's behaviour word (bits 15 to 7 of +0x74; not a call).
    fn set_placement_value(&mut self, actor: ActorIndex, value: u32);
    /// `func_800E9DC4`, `func_800E9D68`, `func_800E9D90`: the node props of a cube's run, in order, each with the
    /// placement a spawn passes on; none for a cube with no node props.
    fn cube_props_with_placements(&mut self, cube: CubeRef) -> Vec<(NodePropRef, NodeProp)>;
}

/// The first movable jiggy of the world the level holds (`func_80800000_gccollectDll`): the fixed one of
/// `FIXED_LEVEL`, else the first jiggy whose world is the level; `None` if there is none (the original's -1).
#[doc(alias = "func_80800000_gccollectDll")]
pub fn world_first_jiggy<W: MapSetupServices>(world: &W) -> Option<u32> {
    let level = world.current_level();
    if level == FIXED_LEVEL {
        return Some(FIXED_FIRST_JIGGY);
    }
    let data = &world.collectibles().data;
    CollectibleCategory::JIGGIES
        .indices()
        .map(|number| CollectibleRef::new(number as u32, CollectibleCategory::JIGGIES))
        .find(|&jiggy| data.world_of(jiggy) == i32::from(level.0))
        .map(|jiggy| jiggy.index)
}

/// Clears the *collected* and the *spawned* flags of a category's items, from the first to the last **exclusive**
/// (`gccollectDll_entrypoint_0` \[D\]).
#[doc(alias = "gccollectDll_entrypoint_0")]
#[doc(alias = "_gccollectDll_entrypoint_0")]
pub fn clear_category_flags<W: CollectibleServices>(world: &mut W, category: CollectibleCategory) {
    let numbers = category.indices();
    for number in *numbers.start()..*numbers.end() {
        let item = CollectibleRef::new(number as u32, category);
        if let Some(flag) = world.collectibles().data.collected_flag(item) {
            world.clear_progress_flag(flag);
        }
        if let Some(flag) = world.collectibles().data.spawn_flag(item) {
            world.clear_progress_flag(flag);
        }
    }
}

/// Clears the flags of all nine categories: a new game (`gccollectDll_entrypoint_1` and `_2`).
#[doc(alias = "gccollectDll_entrypoint_1")]
#[doc(alias = "gccollectDll_entrypoint_2")]
#[doc(alias = "_gccollectDll_entrypoint_1")]
#[doc(alias = "_gccollectDll_entrypoint_2")]
pub fn clear_all_collectible_flags<W: CollectibleServices>(world: &mut W) {
    for category in 0..CollectibleCategory::COUNT as u32 {
        clear_category_flags(world, CollectibleCategory(category));
    }
}

/// The original's empty hook (`gccollectDll_entrypoint_3`): its call is dropped.
#[doc(alias = "gccollectDll_entrypoint_3")]
#[doc(alias = "_gccollectDll_entrypoint_3")]
pub fn collect_nothing() {}

/// A map's start: finds the world's first movable jiggy and, if it has any, shuffles the Jinjo families (once per
/// game), empties the ten slots and, outside a cutscene, awards the jiggies of the complete families
/// (`gccollectDll_entrypoint_4`).
#[doc(alias = "gccollectDll_entrypoint_4")]
#[doc(alias = "_gccollectDll_entrypoint_4")]
pub fn register_map_collectibles<W: MapSetupServices>(world: &mut W) {
    let first = world_first_jiggy(world);
    world.collectibles_mut().set_first_jiggy(first);
    if first.is_none() {
        return;
    }
    shuffle_jinjo_families(world);
    world.collectibles_mut().movable_jiggies = [MovableJiggy::default(); SLOTS as usize];
    if !world.in_cutscene() {
        world.award_jinjo_family_jiggies();
    }
}

/// A map's end: the virtual rewards that were spawned and not collected are no longer spawned
/// (`gccollectDll_entrypoint_5`); nothing for a world without movable jiggies.
#[doc(alias = "gccollectDll_entrypoint_5")]
#[doc(alias = "_gccollectDll_entrypoint_5")]
pub fn free_map_collectibles<W: CollectibleServices>(world: &mut W) {
    if world.collectibles().first_jiggy().is_none() {
        return;
    }
    for key in world.collectibles().data.map_setup.virtual_rewards {
        let reward = item_of(key);
        if collected_state(world, reward) == 0 && is_spawned(world, reward) {
            set_spawned(world, reward, false);
        }
    }
}

/// The item a table's (number, category) pair names; the halfwords widen with their sign as the original's do.
fn item_of(key: ItemKey) -> CollectibleRef {
    let widen = |half: i16| i32::from(half) as u32;
    CollectibleRef::new(widen(key.index), CollectibleCategory(widen(key.category)))
}

/// The first movable jiggy of a map that keeps its jiggies across a map change: none for a world without movable
/// jiggies and for the fixed level (the guard of `gccollectDll_entrypoint_6` and `_7`).
fn kept_first_jiggy<W: CollectibleServices>(world: &W) -> Option<u32> {
    let first = world.collectibles().first_jiggy()?;
    (first != FIXED_FIRST_JIGGY).then_some(first)
}

/// Appends what a map being left keeps of its movable jiggies to `data` (`gccollectDll_entrypoint_6`): see
/// [`store_movable_jiggies`]; nothing for a map that keeps none.
#[doc(alias = "gccollectDll_entrypoint_6")]
#[doc(alias = "_gccollectDll_entrypoint_6")]
pub fn store_map_collectibles<W: CollectibleServices>(world: &mut W, data: &mut Vec<u8>) {
    if let Some(first) = kept_first_jiggy(world) {
        store_movable_jiggies(world, first, data);
    }
}

/// Whether the jiggy is one that the map's store keeps: not collected, spawned by a flag of its own that is set,
/// on the map that is current, and no virtual reward.
fn is_kept_jiggy<W: CollectibleServices>(world: &mut W, jiggy: u32) -> bool {
    let item = CollectibleRef::new(jiggy, CollectibleCategory::JIGGIES);
    if collected_state(world, item) != 0 {
        return false;
    }
    let Some(flag) = world.collectibles().data.spawn_flag(item) else {
        return false;
    };
    let stored_map = world.collectibles().map(item);
    i32::from(world.current_map().0) == stored_map
        && !world.collectibles().data.map_setup.is_virtual_reward(item)
        && world.progress_flag(flag)
}

/// Appends the kept movable jiggies of the ten from `first` on (`func_808003E0_gccollectDll`): the count as a
/// halfword and a halfword of padding, then per jiggy its slot as a halfword and its position as three halfwords
/// (the floats cut to whole numbers), all big-endian as the console keeps them.
#[doc(alias = "func_808003E0_gccollectDll")]
pub fn store_movable_jiggies<W: CollectibleServices>(
    world: &mut W,
    first: u32,
    data: &mut Vec<u8>,
) {
    let jiggies = first..first + SLOTS;
    let mut count = 0_i16;
    for jiggy in jiggies.clone() {
        count += i16::from(is_kept_jiggy(world, jiggy));
    }
    data.extend_from_slice(&count.to_be_bytes());
    data.extend_from_slice(&[0; 2]);
    for (slot, jiggy) in (0_i16..).zip(jiggies) {
        if !is_kept_jiggy(world, jiggy) {
            continue;
        }
        let item = CollectibleRef::new(jiggy, CollectibleCategory::JIGGIES);
        let position = world
            .collectibles()
            .position(item)
            .expect("collectibles: a movable jiggy has its slot");
        let mut whole = ShortVec3::default();
        float_to_short(&mut whole, &position);
        for half in [slot, whole.x, whole.y, whole.z] {
            data.extend_from_slice(&half.to_be_bytes());
        }
    }
}

/// Restores the movable jiggies a map stored from the start of `data`; the bytes it read
/// (`gccollectDll_entrypoint_7`); nothing for a map that keeps none.
///
/// # Panics
///
/// If `data` is shorter than its count says (see [`restore_movable_jiggies`]).
#[doc(alias = "gccollectDll_entrypoint_7")]
#[doc(alias = "_gccollectDll_entrypoint_7")]
pub fn restore_map_collectibles<W: MapSetupServices>(world: &mut W, data: &[u8]) -> usize {
    match kept_first_jiggy(world) {
        Some(_) => restore_movable_jiggies(world, data),
        None => 0,
    }
}

/// Spawns the movable jiggies of the records in `data` that are spawned and not collected
/// (`func_80800660_gccollectDll`); the bytes the records took, four of header and eight each. A negative count has
/// no records.
///
/// # Panics
///
/// If `data` is shorter than its count says.
#[doc(alias = "func_80800660_gccollectDll")]
pub fn restore_movable_jiggies<W: MapSetupServices>(world: &mut W, data: &[u8]) -> usize {
    let halfword = |at: usize| {
        let bytes = data
            .get(at..at + 2)
            .expect("collectibles: the stored jiggies are shorter than their count");
        i16::from_be_bytes([bytes[0], bytes[1]])
    };
    let count = usize::try_from(halfword(0)).unwrap_or(0);
    for record in 0..count {
        let at = 4 + record * 8;
        let first = world
            .collectibles()
            .first_jiggy()
            .map_or(-1, |first| first as i32);
        let jiggy = first.wrapping_add(i32::from(halfword(at))) as u32;
        let item = CollectibleRef::new(jiggy, CollectibleCategory::JIGGIES);
        if is_spawned(world, item) && collected_state(world, item) == 0 {
            let position = ShortVec3::new(halfword(at + 2), halfword(at + 4), halfword(at + 6));
            spawn_movable_jiggy(world, jiggy, position);
        }
    }
    4 + count * 8
}

/// Whether the reflection word is not the clean one and the collectible is to be untouchable (the anti-tamper
/// check of the two spawns).
///
/// # Panics
///
/// "collectibles: the spawn made no actor" if the check fails and there is no actor to take the collision from.
fn guard_against_tampering<W: MapSetupServices>(world: &mut W, actor: Option<ActorIndex>) {
    if world.reflection_value() & 0xFF != CLEAN_REFLECTION {
        let actor = actor.expect("collectibles: the spawn made no actor");
        world.make_uncollidable(actor);
    }
}

/// Spawns the actor of a movable jiggy at a point and enters it in the jiggy's slot (`func_808005BC_gccollectDll`):
/// the map it was spawned on, its marker, its number and what it is like ([`announce`]).
///
/// # Panics
///
/// "collectibles: the spawn made no actor" (the original reads the actor's marker through a null pointer).
#[doc(alias = "func_808005BC_gccollectDll")]
pub fn spawn_movable_jiggy<W: MapSetupServices>(world: &mut W, jiggy: u32, position: ShortVec3) {
    let item = CollectibleRef::new(jiggy, CollectibleCategory::JIGGIES);
    let mut whole = IntVec3::default();
    short_to_int(&mut whole, &position);
    let actor = world
        .spawn_actor_with_argument(JIGGY_ACTOR, &whole, 0, SpawnArgument::NONE)
        .expect("collectibles: the spawn made no actor");
    store_current_map(world, item);
    let marker = world.actor_marker(actor);
    world.collectibles_mut().set_marker(item, marker);
    announce(world, actor, item);
    guard_against_tampering(world, Some(actor));
}

/// A jiggy prop of a cube (`func_808007D8_gccollectDll`): a jiggy that is spawned, not collected and has no actor
/// yet is spawned at the prop; for any other the prop's position is stored in the slot.
#[doc(alias = "func_808007D8_gccollectDll")]
pub fn set_up_jiggy_prop<W: MapSetupServices>(world: &mut W, jiggy: u32, position: ShortVec3) {
    let item = CollectibleRef::new(jiggy, CollectibleCategory::JIGGIES);
    if is_spawned(world, item)
        && collected_state(world, item) == 0
        && world.collectibles().marker(item).is_none()
    {
        spawn_movable_jiggy(world, jiggy, position);
        return;
    }
    let mut at = Vec3::default();
    short_to_float(&mut at, &position);
    world.collectibles_mut().set_position(item, &at);
}

/// Spawns the actor of a collectible prop if the item is spawned and not collected (`func_80800890_gccollectDll`):
/// the category's actor at the prop, with the item's number as the yaw and the prop's placement as the argument.
/// `None` for an item that is not to be spawned.
///
/// # Panics
///
/// "collectibles: category {n} has no actor entry" for a category past the table;
/// "collectibles: the spawn made no actor" for a tampered game whose spawn made none.
#[doc(alias = "func_80800890_gccollectDll")]
pub fn spawn_prop_collectible<W: MapSetupServices>(
    world: &mut W,
    item: CollectibleRef,
    position: ShortVec3,
    placement: NodePropRef,
) -> Option<ActorIndex> {
    if !is_spawned(world, item) || collected_state(world, item) != 0 {
        return None;
    }
    let mut whole = IntVec3::default();
    short_to_int(&mut whole, &position);
    let actor_id = world
        .collectibles()
        .data
        .map_setup
        .category_actor(item.category);
    let actor = world.spawn_actor_with_argument(
        actor_id,
        &whole,
        item.index as i32,
        SpawnArgument::from_placement(placement),
    );
    guard_against_tampering(world, actor);
    actor
}

/// The category whose collectible a prop of this actor id places; `None` for any other id.
const fn prop_category(prop_id: u16) -> Option<CollectibleCategory> {
    match prop_id {
        0x1F5 => Some(CollectibleCategory::JINJOS),
        0x1F6 => Some(CollectibleCategory::JIGGIES),
        0x1F7 => Some(CollectibleCategory::EMPTY_HONEYCOMBS),
        0x1F8 => Some(CollectibleCategory::GLOWBOS),
        0x201 => Some(CollectibleCategory::CHEATO_PAGES),
        0x29D => Some(CollectibleCategory::DOUBLOONS),
        0x4E6 => Some(CollectibleCategory::BIG_TOP_TICKETS),
        _ => None,
    }
}

/// Sets up the collectible props of a cube (`gccollectDll_entrypoint_8`), in a world with movable jiggies: a prop of
/// an actor-placing node that names an item of the world (or of none) spawns it. A jiggy goes through
/// [`set_up_jiggy_prop`]; a Glowbo also gets the prop's radius as its placement value; every spawned actor is told
/// who it is ([`announce`]).
#[doc(alias = "gccollectDll_entrypoint_8")]
#[doc(alias = "_gccollectDll_entrypoint_8")]
pub fn set_up_cube_collectibles<W: MapSetupServices>(world: &mut W, cube: CubeRef) {
    if world.collectibles().first_jiggy().is_none() {
        return;
    }
    let level = i32::from(world.current_level().0);
    for (placement, prop) in world.cube_props_with_placements(cube) {
        if prop.shape.kind() != NodeKind::ACTOR {
            continue;
        }
        let Some(category) = prop_category(prop.id) else {
            continue;
        };
        let item = CollectibleRef::new(prop.parameter.high(), category);
        if !item.is_in_range() {
            continue;
        }
        let item_world = world.collectibles().data.world_of(item);
        if item_world != level && item_world != -1 {
            continue;
        }
        let actor = match category {
            CollectibleCategory::JIGGIES => {
                set_up_jiggy_prop(world, item.index, prop.position);
                None
            }
            CollectibleCategory::GLOWBOS => {
                let actor = spawn_prop_collectible(world, item, prop.position, placement);
                if let Some(actor) = actor {
                    world.set_placement_value(actor, prop.shape.radius());
                }
                actor
            }
            _ => spawn_prop_collectible(world, item, prop.position, placement),
        };
        if let Some(actor) = actor {
            announce(world, actor, item);
        }
    }
}
