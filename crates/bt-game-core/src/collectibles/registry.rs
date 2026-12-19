//! The registry's functions: what the flags say about an item, the counts,
//! the spawns and the Jinjo families (`core2/1EA9160.c`). They run over
//! [`CollectibleServices`]; the lookups that need no service are methods of
//! [`CollectiblesData`](super::CollectiblesData) and
//! [`Collectibles`](super::Collectibles).
//!
//! # Equivalence decisions
//!
//! - **\[D\]** `func_800D0B08` and `func_800D0B38` are one function with
//!   `spawned` as the argument ([`set_spawned`]): the original's first is
//!   declared without parameters and passes its callers' argument registers
//!   on to `func_800D0908`.
//! - **\[D\]** `func_800CFA90` returns whether it shuffled (`bool`; the
//!   original's 0 and 1).
//! - **\[D\]** The counts return `i32`; `func_800CFC8C` is `u32` in the
//!   original and returns -1 for a category past the nine (the same bits).
//! - **\[E\]** `func_800D0CE0` and `func_800D0DAC` need an actor from the
//!   spawn: the original reads through a null pointer when the spawn made
//!   none, or for a mode or category its switch does not name (it leaves
//!   `actor` unset). The port panics there; the callers pass the modes 0 to 6
//!   and the categories 0 to 4, 7 and 8.
//! - **\[E\]** An item without a position (`None`) takes the position of its
//!   movable-jiggy slot; for another item the original reads uninitialised
//!   stack, the port panics.
//! - **\[E\]** `func_800D119C` takes the marker of the jiggy's actor; with
//!   none the original passes null on, the port panics.

use super::{CollectibleCategory, CollectibleRef, CollectibleServices};
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::deferred::{marker_word, word_marker};
use crate::actors::framework::kind::ActorId;
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::messages::Message;
use crate::subsystems::progress::GameFlag;
use crate::subsystems::ui::HudItem;
use bt_core::math::color::IntRgb;
use bt_core::math::vec3::{IntVec3, Vec3, float_to_int};
use bt_render::lighting::light_list::LightId;

/// The HUD counter of the jiggies.
const JIGGY_COUNTER: HudItem = HudItem(0xD6);
/// The HUD counter of the notes.
const NOTE_COUNTER: HudItem = HudItem(0xD0);

/// The Jinjo families' first game flag: the shuffle runs once per game
/// (`func_800DA9E4(0x6A0, 1)`).
const SHUFFLED_FLAG: GameFlag = GameFlag(0x6A0);
/// Set when the shuffle's seed has been drawn.
const SEED_DRAWN_FLAG: GameFlag = GameFlag(0x379);
/// The five flags that keep the shuffle's seed.
const SEED_COUNTER: GameFlag = GameFlag(0x37A);

/// The row of the bounce a spawn mode uses ([`spawn_actor`]); modes 2 and 3
/// spawn at a point instead.
const fn bounce_row(mode: u32) -> Option<usize> {
    match mode {
        0 => Some(0x1C),
        1 => Some(0x1D),
        4 => Some(0x1E),
        5 => Some(0x1F),
        6 => Some(0x20),
        _ => None,
    }
}

/// Whether an item's flag counts as set: the flag, or a cutscene or replay
/// that shows everything as it is (the flags' order of testing is the
/// original's).
fn flag_is_set<W: CollectibleServices>(world: &mut W, flag: GameFlag) -> bool {
    world.progress_flag(flag) || world.ending_cutscene_runs() || world.in_replay_mode()
}

/// Whether an item has been spawned (`func_800D0A9C`); an item without a
/// *spawned* flag always has.
#[doc(alias = "func_800D0A9C")]
pub fn is_spawned<W: CollectibleServices>(world: &mut W, item: CollectibleRef) -> bool {
    match world.collectibles().data.spawn_flag(item) {
        Some(flag) => flag_is_set(world, flag),
        None => true,
    }
}

/// Sets or clears an item's *spawned* flag (`func_800D0B08`,
/// `func_800D0B38`); nothing for an item without one.
#[doc(alias = "func_800D0B08")]
#[doc(alias = "func_800D0B38")]
pub fn set_spawned<W: CollectibleServices>(world: &mut W, item: CollectibleRef, spawned: bool) {
    let Some(flag) = world.collectibles().data.spawn_flag(item) else {
        return;
    };
    if spawned {
        world.set_progress_flag(flag);
    } else {
        world.clear_progress_flag(flag);
    }
}

/// 1 if an item is collected, 0 if not, -1 if it has no flag
/// (`func_800D0B68`).
#[doc(alias = "func_800D0B68")]
pub fn collected_state<W: CollectibleServices>(world: &mut W, item: CollectibleRef) -> i32 {
    match world.collectibles().data.collected_flag(item) {
        Some(flag) => i32::from(flag_is_set(world, flag)),
        None => -1,
    }
}

/// How many items of a category the player has collected, the notes
/// weighted by their nests (`func_800D035C`). An item without a flag counts
/// (its state is -1).
#[doc(alias = "func_800D035C")]
pub fn collected_count<W: CollectibleServices>(world: &mut W, category: i32) -> i32 {
    count_collected(world, CollectibleCategory(category as u32))
}

/// [`collected_count`] of a typed category.
fn count_collected<W: CollectibleServices>(world: &mut W, category: CollectibleCategory) -> i32 {
    let mut count = 0;
    for index in category.indices() {
        let item = CollectibleRef::new(index as u32, category);
        if collected_state(world, item) == 0 {
            continue;
        }
        count += if category == CollectibleCategory::NOTES {
            let nest = *world.collectibles().data.nest(item);
            world.nest_value(nest.actor_id())
        } else {
            1
        };
    }
    count
}

/// How many items of a category the player has collected in a world
/// (`func_800D0018`): the Jade statues, doubloons and tickets have no world
/// and count whole. `level` is the game's world number.
#[doc(alias = "func_800D0018")]
pub fn collected_in_world<W: CollectibleServices>(
    world: &mut W,
    category: CollectibleCategory,
    level: i32,
) -> i32 {
    let mut count = 0;
    for index in category.indices() {
        let item = CollectibleRef::new(index as u32, category);
        if collected_state(world, item) == 0 {
            continue;
        }
        count += match category {
            CollectibleCategory::JINJOS
            | CollectibleCategory::JIGGIES
            | CollectibleCategory::EMPTY_HONEYCOMBS
            | CollectibleCategory::GLOWBOS
            | CollectibleCategory::CHEATO_PAGES => {
                i32::from(world.collectibles().data.world_of(item) == level)
            }
            CollectibleCategory::NOTES => {
                let nest = *world.collectibles().data.nest(item);
                if i32::from(nest.world) == level {
                    world.nest_value(nest.actor_id())
                } else {
                    0
                }
            }
            _ => 1,
        };
    }
    count
}

/// How many items of a category lie in a world (`func_800CFC8C`): the notes
/// weighted by their nests, the Jade statues, doubloons and tickets all of
/// them, -1 for a category past the nine.
#[doc(alias = "func_800CFC8C")]
pub fn located_in_world<W: CollectibleServices>(
    world: &mut W,
    category: CollectibleCategory,
    level: i32,
) -> i32 {
    let indices = category.indices();
    match category {
        CollectibleCategory::JINJOS
        | CollectibleCategory::JIGGIES
        | CollectibleCategory::EMPTY_HONEYCOMBS
        | CollectibleCategory::GLOWBOS
        | CollectibleCategory::CHEATO_PAGES => {
            let data = &world.collectibles().data;
            let items = indices.map(|index| CollectibleRef::new(index as u32, category));
            items.filter(|&item| data.world_of(item) == level).count() as i32
        }
        CollectibleCategory::NOTES => {
            let mut count = 0;
            for index in indices {
                let nest = *world
                    .collectibles()
                    .data
                    .nest(CollectibleRef::new(index as u32, category));
                if i32::from(nest.world) == level {
                    count += world.nest_value(nest.actor_id());
                }
            }
            count
        }
        CollectibleCategory::JADE_STATUES
        | CollectibleCategory::DOUBLOONS
        | CollectibleCategory::BIG_TOP_TICKETS => *indices.end() - *indices.start() + 1,
        _ => -1,
    }
}

/// Whether an item is collected in a save image (`func_800D046C`); `None` if
/// the image has no such flag.
#[doc(alias = "func_800D046C")]
pub fn collected_in_save<W: CollectibleServices>(
    world: &mut W,
    save: &[u8],
    item: CollectibleRef,
) -> Option<bool> {
    let flag = world.collectibles().data.collected_flag(item);
    world.saved_flag(save, flag.unwrap_or(GameFlag(0)))
}

/// How many items of a category a save image has collected
/// (`func_800D04A0`).
#[doc(alias = "func_800D04A0")]
pub fn count_in_save<W: CollectibleServices>(
    world: &mut W,
    save: &[u8],
    category: CollectibleCategory,
) -> i32 {
    let mut count = 0;
    for index in category.indices() {
        let item = CollectibleRef::new(index as u32, category);
        if collected_in_save(world, save, item) == Some(true) {
            count += 1;
        }
    }
    count
}

/// Tells every actor that a Jinjo or a jiggy was collected (the argument is
/// the packed item).
fn announce_collected<W: CollectibleServices>(world: &mut W, item: CollectibleRef) {
    world.broadcast_message(Message::COLLECTIBLE_COLLECTED, item.packed() as i32);
}

/// Marks an item collected (`func_800D0BD4`): its flag, then, for a jiggy,
/// its HUD count and the announcement, for a Jinjo the announcement, for a
/// note its HUD count. Nothing for an item without a flag.
#[doc(alias = "func_800D0BD4")]
pub fn mark_collected<W: CollectibleServices>(world: &mut W, item: CollectibleRef) {
    let Some(flag) = world.collectibles().data.collected_flag(item) else {
        return;
    };
    world.set_progress_flag(flag);
    match item.category {
        CollectibleCategory::JINJOS => announce_collected(world, item),
        CollectibleCategory::JIGGIES => {
            let count = count_collected(world, CollectibleCategory::JIGGIES);
            world.set_counter(JIGGY_COUNTER, count, 0);
            announce_collected(world, item);
        }
        CollectibleCategory::NOTES => {
            let count = count_collected(world, CollectibleCategory::NOTES);
            world.set_counter(NOTE_COUNTER, count, 0);
        }
        _ => {}
    }
}

/// Collects a jiggy (`func_800D0C78`): spawned, collected, and the jingle
/// unless `silent`. Nothing for another category.
#[doc(alias = "func_800D0C78")]
pub fn collect_jiggy<W: CollectibleServices>(world: &mut W, jiggy: CollectibleRef, silent: bool) {
    if jiggy.category != CollectibleCategory::JIGGIES {
        return;
    }
    set_spawned(world, jiggy, true);
    mark_collected(world, jiggy);
    if !silent {
        world.start_track(5);
    }
}

/// How many Jinjos of a family are collected (`func_800D1338`).
#[doc(alias = "func_800D1338")]
pub fn jinjos_found<W: CollectibleServices>(world: &mut W, family: u32) -> i32 {
    let mut count = 0;
    for jinjo in CollectibleCategory::JINJOS.indices() {
        let jinjo = CollectibleRef::new(jinjo as u32, CollectibleCategory::JINJOS);
        if world.collectibles().jinjo_family(jinjo.index) != family {
            continue;
        }
        if collected_state(world, jinjo) != 0 {
            count += 1;
        }
    }
    count
}

/// Gives each of the 45 Jinjos a family, 0 to 8, family `f` getting `f + 1`
/// of them (`func_800CFA90`), the draw seeded from the saved seed. Once per
/// game: `false` if it has run.
#[doc(alias = "func_800CFA90")]
pub fn shuffle_jinjo_families<W: CollectibleServices>(world: &mut W) -> bool {
    if world.replace_progress_flag(SHUFFLED_FLAG, true) {
        return false;
    }
    let seed = if world.progress_flag(SEED_DRAWN_FLAG) {
        world.progress_counter(SEED_COUNTER, 5)
    } else {
        let seed = world.rng().next_int_in(0, 0x21);
        world.set_progress_counter(SEED_COUNTER, seed, 5);
        world.set_progress_flag(SEED_DRAWN_FLAG);
        seed
    };
    let rng = world.rng();
    rng.save_seeds();
    rng.set_primary_seed(seed as u32);
    let mut members = [0usize; 9];
    let mut families = [0u8; 45];
    for family_of in &mut families {
        let mut family = rng.next_int_in(0, 9) as usize;
        while family < members[family] {
            family = rng.next_int_in(0, 9) as usize;
        }
        members[family] += 1;
        *family_of = family as u8;
    }
    rng.restore_seeds();
    world.collectibles_mut().jinjo_families = families;
    true
}

/// Tells a new collectible who it is and how it behaves (`func_800CFBC8`):
/// its number, then whether it stays active everywhere, falls in and has a
/// light.
#[doc(alias = "func_800CFBC8")]
pub fn announce<W: CollectibleServices>(world: &mut W, actor: ActorIndex, item: CollectibleRef) {
    world.send_to_actor(actor, Message::COLLECTIBLE_NUMBER, item.index as i32);
    if world.collectibles().data.stays_active(item) {
        world.reset_activity_radius(actor, true);
    }
    if world.collectibles().data.falls_in(item) {
        world.send_to_actor(actor, Message::COLLECTIBLE_FALLS, 1);
    }
    if world.collectibles().data.light_row(item).is_some() {
        world.send_to_actor(actor, Message::COLLECTIBLE_LIGHT, 1);
    }
}

/// Sets a light up from its item's row of the light table (`func_800CF9E4`).
///
/// # Panics
///
/// "collectibles: no light row" for an item without one (the original reads
/// the 16 bytes before the table).
#[doc(alias = "func_800CF9E4")]
pub fn set_up_light<W: CollectibleServices>(world: &mut W, item: CollectibleRef, light: LightId) {
    let data = &world.collectibles().data;
    let row = data
        .light_row(item)
        .map(|row| data.lights[usize::from(row)])
        .expect("collectibles: no light row");
    let [red, green, blue] = row.colour.map(i32::from);
    world.set_light_radii(light, row.radii);
    world.set_light_colour(light, &IntRgb::new(red, green, blue));
    world.set_light_flags(light, i32::from(row.flags));
}

/// What [`spawn_actor`] made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpawnedActor {
    /// The new actor.
    pub actor: ActorIndex,
    /// Whether the spawn mode lets it sparkle (the original's out flag is
    /// its inverse: mode 3 sets it).
    pub sparkles: bool,
}

/// Spawns an actor at a point as the mode says (`func_800D0CE0`): modes 0, 1,
/// 4, 5 and 6 through a row of the bounce, 2 and 3 straight (3 without the
/// sparkles).
///
/// # Panics
///
/// "collectibles: unknown spawn mode" and "collectibles: the spawn made no
/// actor" (see the module's equivalence decisions).
#[doc(alias = "func_800D0CE0")]
pub fn spawn_actor<W: CollectibleServices>(
    world: &mut W,
    actor_id: ActorId,
    position: &Vec3,
    mode: u32,
) -> SpawnedActor {
    let (actor, sparkles) = match (mode, bounce_row(mode)) {
        (_, Some(row)) => (world.spawn_bounce_as(row, position, actor_id), true),
        (2, None) => (world.spawn_at_point(actor_id, position), true),
        (3, None) => (world.spawn_at_point(actor_id, position), false),
        _ => panic!("collectibles: unknown spawn mode {mode}"),
    };
    SpawnedActor {
        actor: actor.expect("collectibles: the spawn made no actor"),
        sparkles,
    }
}

/// The actor id of a category's collectible, and whether the actor takes the
/// sparkle message of a mode that sparkles.
///
/// # Panics
///
/// For a category that has no actor (the Jade statues, the notes and those
/// past the nine; the original leaves its `actor` unset).
fn actor_of(category: CollectibleCategory) -> (ActorId, bool) {
    match category {
        CollectibleCategory::JIGGIES => (ActorId(0x21F), true),
        CollectibleCategory::JINJOS => (ActorId(0x1F4), true),
        CollectibleCategory::CHEATO_PAGES => (ActorId(0x136), true),
        CollectibleCategory::EMPTY_HONEYCOMBS => (ActorId(0x220), false),
        CollectibleCategory::GLOWBOS => (ActorId(0x21B), false),
        CollectibleCategory::DOUBLOONS => (ActorId(0x4E5), false),
        CollectibleCategory::BIG_TOP_TICKETS => (ActorId(0x3C6), false),
        CollectibleCategory(other) => panic!("collectibles: category {other} has no actor"),
    }
}

/// Spawns the actor of an item (`func_800D0DAC`) and tells it who it is
/// ([`announce`]); a jiggy's marker is kept in its slot. If the parent
/// marker belongs to an actor, that actor is told to release the new one.
/// The new actor's marker.
#[doc(alias = "func_800D0DAC")]
pub fn spawn_packed<W: CollectibleServices>(
    world: &mut W,
    item: CollectibleRef,
    position: &Vec3,
    mode: u32,
    parent: Option<MarkerId>,
) -> Option<MarkerId> {
    let (actor_id, sparkling_kind) = actor_of(item.category);
    let spawned = spawn_actor(world, actor_id, position, mode);
    let actor = spawned.actor;
    if sparkling_kind && spawned.sparkles {
        world.send_to_actor(actor, Message::COLLECTIBLE_SPARKLES, 1);
    }
    if item.category == CollectibleCategory::JIGGIES {
        let marker = world.actor_marker(actor);
        world.collectibles_mut().set_marker(item, marker);
    }
    announce(world, actor, item);
    let marker = world.actor_marker(actor);
    if let Some(parent) = parent.filter(|&parent| world.marker_has_actor(parent)) {
        world.set_reply_pointer(marker);
        world.send_to_marker(parent, Message::RELEASE_HELD, item.packed() as i32);
    }
    marker
}

/// The deferred call of [`spawn_collectible`] (`func_800D0F9C`): the words
/// are the packed item, the position's three whole numbers, the mode and the
/// parent marker's word.
///
/// # Panics
///
/// If the call carries other than six words.
#[doc(alias = "func_800D0F9C")]
pub fn spawn_deferred<W: CollectibleServices>(world: &mut W, words: &[u32]) {
    let [packed, x, y, z, mode, parent] =
        <[u32; 6]>::try_from(words).expect("a deferred collectible spawn carries six words");
    let whole = |word: u32| word as i32 as f32;
    let position = Vec3::new(whole(x), whole(y), whole(z));
    spawn_packed(
        world,
        CollectibleRef::unpack(packed),
        &position,
        mode,
        word_marker(parent),
    );
}

/// Remembers the map a movable jiggy is spawned in: the current one, in the
/// jiggy's slot (`func_800D053C`); nothing for another item.
#[doc(alias = "func_800D053C")]
pub fn store_current_map<W: CollectibleServices>(world: &mut W, item: CollectibleRef) {
    if world.collectibles().slot_of(item).is_some() {
        let map = world.current_map();
        world.collectibles_mut().set_map(item, map.0 as i16);
    }
}

/// Marks an item spawned and remembers the map a jiggy of the ten was spawned
/// in; the position to spawn it at: the given one or the slot's.
fn begin_spawn<W: CollectibleServices>(
    world: &mut W,
    item: CollectibleRef,
    position: Option<&Vec3>,
) -> Vec3 {
    set_spawned(world, item, true);
    store_current_map(world, item);
    position.copied().unwrap_or_else(|| {
        world
            .collectibles()
            .position(item)
            .expect("collectibles: no position and no slot to take it from")
    })
}

/// Whether an item is to be spawned: neither spawned nor collected.
fn is_to_spawn<W: CollectibleServices>(world: &mut W, item: CollectibleRef) -> bool {
    !is_spawned(world, item) && collected_state(world, item) == 0
}

/// Spawns an item after the actor loop unless it is spawned or collected
/// (`func_800D1000`); the position comes through the deferred call as whole
/// numbers, and without one the slot's.
#[doc(alias = "func_800D1000")]
pub fn spawn_collectible<W: CollectibleServices>(
    world: &mut W,
    item: CollectibleRef,
    position: Option<&Vec3>,
    mode: u32,
    parent: Option<MarkerId>,
) {
    if !is_to_spawn(world, item) {
        return;
    }
    let position = begin_spawn(world, item, position);
    let mut whole = IntVec3::default();
    float_to_int(&mut whole, &position);
    let words = [
        item.packed(),
        whole.x as u32,
        whole.y as u32,
        whole.z as u32,
        mode,
        parent.map_or(0, marker_word),
    ];
    world.defer_call(spawn_deferred::<W>, &words);
}

/// Spawns an item at once unless it is spawned or collected
/// (`func_800D10D4`); the marker of the new actor.
#[doc(alias = "func_800D10D4")]
pub fn spawn_collectible_now<W: CollectibleServices>(
    world: &mut W,
    item: CollectibleRef,
    position: Option<&Vec3>,
    mode: u32,
    parent: Option<MarkerId>,
) -> Option<MarkerId> {
    if !is_to_spawn(world, item) {
        return None;
    }
    let position = begin_spawn(world, item, position);
    spawn_packed(world, item, &position, mode, parent)
}

/// Takes a spawned, uncollected item away (`func_800D119C`): a jiggy's actor
/// is marked for deletion and forgotten, then the *spawned* flag is cleared.
#[doc(alias = "func_800D119C")]
pub fn despawn_collectible<W: CollectibleServices>(world: &mut W, item: CollectibleRef) {
    if collected_state(world, item) != 0 || !is_spawned(world, item) {
        return;
    }
    if item.category == CollectibleCategory::JIGGIES {
        let marker = world
            .collectibles()
            .marker(item)
            .expect("collectibles: a spawned jiggy has no actor");
        world.mark_marker_for_deletion(marker);
        world.collectibles_mut().set_marker(item, None);
    }
    set_spawned(world, item, false);
}

/// Where an item's actor is (`func_800D1218`); `None` if it has none.
#[doc(alias = "func_800D1218")]
pub fn collectible_position<W: CollectibleServices>(
    world: &mut W,
    item: CollectibleRef,
) -> Option<Vec3> {
    let marker = world.collectibles().marker(item)?;
    let actor = world.actor_of_marker(marker);
    Some(world.actor_position(actor))
}

/// Moves an item's actor, if it has one (`func_800D1254`).
#[doc(alias = "func_800D1254")]
pub fn move_collectible<W: CollectibleServices>(
    world: &mut W,
    item: CollectibleRef,
    position: &Vec3,
) {
    let Some(marker) = world.collectibles().marker(item) else {
        return;
    };
    let actor = world.actor_of_marker(marker);
    world.set_actor_position(actor, position);
    world.sync_marker_rotation(actor);
}
