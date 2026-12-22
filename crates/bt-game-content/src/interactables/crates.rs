//! The breakable crates (`overlays/ch/crate.c`, overlay `chcrate`, 9 functions): three kinds that
//! share their hooks and differ in their descriptors (actor id, model, size).
//!
//! A shot sets the exploder off at the shooter's prop point. When the exploder answers
//! ([`Message::EXPLODED`]) the crate splinters, and its variant decides what is left:
//!
//! - a variant below 0x32 is the number of the crate's own flag ([`opened_flag`]): the crate sets
//!   it and is gone, and it is gone at load when the flag is set already;
//! - a variant of 0x33 and above names what the crate drops ([`spawn_content`], run later by a
//!   deferred call): a pickup actor from the content's table, or the honeycomb collectible once;
//!   the crate stays behind as a broken crate.
//!
//! | Original | Rust |
//! |---|---|
//! | `chcrate_entrypoint_0`, `_1`, `_2` | [`info`], [`big_info`], [`tall_info`] |
//! | `func_80800024_chcrate` | [`first_update`] |
//! | `func_80800064_chcrate` | [`on_message`] |
//! | `func_80800104_chcrate` | [`broken`] |
//! | `chcrate_entrypoint_3` | [`spawn_content`] |
//! | `func_80800380_chcrate` | [`opened_flag`] |
//! | `func_808003AC_chcrate` | [`content_actor`] |
//!
//! - **\[D\] The services are one narrow trait.** [`CratesServices`] adds, to the breakables'
//!   [`BreakServices`], one method per callee of the crates whose port item is bound by more than
//!   the framework. The rest (`spawn_at_point`, `set_collidable`, `clear_prop_flag`, the marker's
//!   prop position, `Actor::set_active`) is called directly and the specification lets its
//!   original run.
//! - **\[D\] The crates keep no `CrateContent` enum.** The content is the variant number, read
//!   by two functions with different sets of cases (the plan's O2).
//! - **\[G\] A content the table does not hold, and a failed spawn, panic** (the original reads
//!   beside the table, and dereferences the null actor).

use super::breakables::{BreakServices, destroyed_exploder};
use crate::interactables::kind_data;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec3::{ShortVec3, Vec3};
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::deferred::{DeferredHook, word_marker};
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, ActorInfo, MessageHook};
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::markers::{
    clear_prop_flag, prop_position, prop_position_f32, set_collidable,
};
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::spawn::spawn_at_point;
use bt_game_core::actors::framework::world::{ParticleScriptRef, SoundScriptRef};
use bt_game_core::actors::framework::{KindEntry, KindState, local_mut};
use bt_game_core::collectibles::{CollectibleCategory, CollectibleRef};
use bt_game_core::subsystems::effects::exploder::kind::ExploderOptions;
use bt_game_core::subsystems::progress::GameFlag;

/// The crate, the big crate and the tall crate (the actor id each is registered under).
pub const CRATE: ActorId = ActorId(0x1F0);
pub const BIG_CRATE: ActorId = ActorId(0x3BC);
pub const TALL_CRATE: ActorId = ActorId(0x3C2);

/// A variant below this is the number of the crate's own flag.
const FIRST_CONTENT_VARIANT: i32 = 0x32;
/// The variant a spawned content is given (the crate that dropped it).
const DROPPED_VARIANT: u32 = 0x32;
/// The flag of a crate whose variant is 0x31 is this plus 0.
const OPENED_BASE: i32 = 0xA40;
/// The variant that drops the honeycomb collectible, once.
pub const HONEYCOMB_CONTENT: i32 = 0x39;
/// The honeycomb the crate drops: item 6 of the empty honeycombs.
const HONEYCOMB: CollectibleRef = CollectibleRef::new(6, CollectibleCategory::EMPTY_HONEYCOMBS);
/// The mode the honeycomb is spawned with.
const HONEYCOMB_MODE: u32 = 3;

/// The options of the explosion at the shooter's prop point.
const EXPLOSION: ExploderOptions = ExploderOptions(4);
/// The radius of the crate's pieces.
const PIECE_RADIUS: i32 = 0x32;
/// The number of splinters.
const SPLINTERS: i32 = 10;
/// The state the broken crate's animation starts in.
const BROKEN_ANIMATION: AnimationIndex = AnimationIndex(2);

/// The crate's local state: where it was hit (words 0 to 2 of the actor's local block).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Crate {
    /// The shooter's prop point, raised by the shooter's radius.
    pub hit_point: Vec3,
}

impl KindState for Crate {}

/// The crates' ROM content.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CrateData {
    /// `D_808004E8_chcrate`, `D_808004F8_chcrate`: the two sounds of the break.
    pub sounds: [SoundScriptRef; 2],
    /// `D_80800508_chcrate`: the splinters' particles.
    pub splinters: ParticleScriptRef,
    /// `D_8080053C_chcrate`: the actor each content drops, by the content's number less 0x32
    /// (entry 0 is not read).
    pub contents: Vec<ActorId>,
}

/// What the crates reach of the rest of the game besides the breakables' services: one method per
/// callee that leaves the content, with the original's name and the port item in its
/// documentation.
pub trait CratesServices: BreakServices {
    /// Starts an explosion of `source` centred on a prop's position (`chexploder_entrypoint_4`;
    /// `exploder::api::explode_at`, `ExploderBounds`).
    fn explode_at(&mut self, source: ActorIndex, position: &ShortVec3, options: ExploderOptions);

    /// The radius of a marker's model or sprite (`func_800EC708`; `markers::radius`,
    /// `ActorWorld + ModelWorld`).
    fn marker_radius(&mut self, marker: MarkerId) -> f32;

    /// Sparks at the actor, as a hit does, without the sound (`func_801096C8`;
    /// `effects::spawn_hit_flash_only`, `FrameworkWorld + CustomHitsWorld + ParticleWorld +
    /// EffectTablesQuery + MarkerKindQuery`).
    fn spawn_hit_flash_only(&mut self, actor: ActorIndex, attacker: Option<MarkerId>);

    /// Starts the animation of a state (`func_80101FDC`; `playback::start_animation`,
    /// `AnimationWorld + EngineWorld`).
    fn start_animation(&mut self, actor: ActorIndex, index: AnimationIndex);

    /// Queues a call of a hook with words after the actor loop (`chbaddiesetup_entrypoint_5`;
    /// `DeferredCalls::push` behind `DeferredWorld::deferred_mut`).
    fn defer_call(&mut self, hook: DeferredHook<Self>, words: &[u32])
    where
        Self: Sized;

    /// 1 if an item is collected, 0 if not, -1 if it has no flag (`func_800D0B68`;
    /// `CollectiblesWorld::collected_state`).
    fn collected_state(&mut self, item: CollectibleRef) -> i32;

    /// Spawns an item through the deferred calls (`func_800D1000`;
    /// `CollectiblesWorld::spawn_collectible`).
    fn spawn_collectible(
        &mut self,
        item: CollectibleRef,
        position: Option<&Vec3>,
        mode: u32,
        parent: Option<MarkerId>,
    );
}

/// The three kinds of the unit with the actor id each is registered under (the positions of their
/// getters in the original's table, `ge/markersDll.c`).
pub fn crates_kinds<W: CratesServices>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![
        (CRATE, entry()),
        (BIG_CRATE, big_entry()),
        (TALL_CRATE, tall_entry()),
    ]
}

/// The crate's entry for the registry.
pub fn entry<W: CratesServices>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(486, 0x8080_0410),
        info: info::<W>,
    }
}

/// The big crate's entry for the registry.
pub fn big_entry<W: CratesServices>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(486, 0x8080_0458),
        info: big_info::<W>,
    }
}

/// The tall crate's entry for the registry.
pub fn tall_entry<W: CratesServices>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(486, 0x8080_04A0),
        info: tall_info::<W>,
    }
}

/// The three descriptors differ in what the game's framework reads (model, size); the hooks of
/// this module are the same.
fn hooks<W: CratesServices>() -> ActorInfo<W> {
    ActorInfo {
        first_update: Some(first_update::<W> as ActorHook<W>),
        on_message: Some(on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The crate's descriptor: the hooks of this module.
#[doc(alias = "chcrate_entrypoint_0")]
pub fn info<W: CratesServices>() -> ActorInfo<W> {
    hooks()
}

/// The big crate's descriptor: the hooks of this module.
#[doc(alias = "chcrate_entrypoint_1")]
pub fn big_info<W: CratesServices>() -> ActorInfo<W> {
    hooks()
}

/// The tall crate's descriptor: the hooks of this module.
#[doc(alias = "chcrate_entrypoint_2")]
pub fn tall_info<W: CratesServices>() -> ActorInfo<W> {
    hooks()
}

/// The flag of the crate's own opening: its variant counts down from 0x31 above 0xA40; `None` for
/// a variant that names a content.
#[doc(alias = "func_80800380_chcrate")]
pub fn opened_flag<W: CratesServices>(world: &W, actor: ActorIndex) -> Option<GameFlag> {
    let variant = world.actors().get(actor).behaviour.placement_value() as i32;
    if variant < FIRST_CONTENT_VARIANT {
        Some(GameFlag(
            (OPENED_BASE + (FIRST_CONTENT_VARIANT - 1 - variant)) as u16,
        ))
    } else {
        None
    }
}

/// The actor a content drops: the content's number less 0x32 indexes the table; 0 for a content
/// at or below 0x32.
///
/// # Panics
///
/// If the table does not reach the content.
#[doc(alias = "func_808003AC_chcrate")]
pub fn content_actor<W: CratesServices>(world: &W, content: i32) -> ActorId {
    let index = content - FIRST_CONTENT_VARIANT;
    if index > 0 {
        let table = &world.content().interactables.crates.contents;
        *table
            .get(index as usize)
            .expect("the crate's content is not in the table")
    } else {
        ActorId(0)
    }
}

/// A crate whose own flag is set when it first updates is gone.
///
/// \[D\] The original returns no value on the path where the flag is clear (it falls off the
/// end); the port returns nothing.
#[doc(alias = "func_80800024_chcrate")]
pub fn first_update<W: CratesServices>(world: &mut W, actor: ActorIndex) {
    if let Some(flag) = opened_flag(world, actor)
        && world.progress_flag(flag)
    {
        world.mark_for_deletion(actor);
    }
}

/// A shot makes the crate set the exploder off at the shooter's prop point, remembering the point
/// raised by the shooter's radius; the exploder's answer breaks it.
///
/// # Panics
///
/// If the shot names no marker (the original reads through the null pointer).
#[doc(alias = "func_80800064_chcrate")]
pub fn on_message<W: CratesServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::SHOT => {
            let attacker = word_marker(argument as u32).expect("the crate is shot by no marker");
            let mut hit_point = prop_position_f32(world, attacker);
            hit_point.y += world.marker_radius(attacker);
            local_mut::<W, Crate>(world, actor).hit_point = hit_point;
            let position = prop_position(world, attacker);
            world.explode_at(actor, &position, EXPLOSION);
        }
        Message::EXPLODED => broken(world, actor),
        _ => return 0,
    }
    1
}

/// The crate splinters. A crate with its own flag sets it and is gone; a crate with a content
/// queues the spawn of the content and stays behind as a broken crate.
#[doc(alias = "func_80800104_chcrate")]
pub fn broken<W: CratesServices>(world: &mut W, actor: ActorIndex) {
    let exploder = destroyed_exploder(world);
    let flag = opened_flag(world, actor);
    world.set_exploder_radius(exploder, PIECE_RADIUS);
    let (position, scale, yaw, variant) = {
        let this = world.actors().get(actor);
        (
            this.position,
            this.scale,
            this.rotation.y,
            this.behaviour.placement_value(),
        )
    };
    let hit_point = local_mut::<W, Crate>(world, actor).hit_point;
    let data = world.content().interactables.crates.clone();
    world.create_from_script(
        &position,
        Some(&hit_point),
        scale,
        SPLINTERS,
        data.splinters,
    );
    world.spawn_hit_flash_only(actor, None);
    world.play_one_shot(actor, &position, data.sounds[0]);
    world.play_one_shot(actor, &position, data.sounds[1]);
    if variant as i32 > FIRST_CONTENT_VARIANT {
        let words = [
            truncate_to_i32(position.x) as u32,
            truncate_to_i32(position.y) as u32,
            truncate_to_i32(position.z) as u32,
            truncate_to_i32(yaw) as u32,
            variant,
        ];
        world.defer_call(spawn_content::<W>, &words);
    } else if let Some(flag) = flag {
        world.set_progress_flag(flag);
    }
    if let Some(_flag) = flag {
        world.mark_for_deletion(actor);
        return;
    }
    world.start_animation(actor, BROKEN_ANIMATION);
    world.actors_mut().get_mut(actor).set_active(false);
    set_collidable(world, actor, false);
    clear_prop_flag(world, actor);
    world
        .actors_mut()
        .get_mut(actor)
        .lifecycle
        .set_visible(false);
}

/// The deferred spawn of a crate's content, from the words the crate queued: the crate's position
/// and yaw as whole numbers, and its variant. A pickup actor is spawned at the point, takes the
/// dropped variant and is set to appear in cutscenes only; the honeycomb is spawned once.
///
/// # Panics
///
/// If the content is not in the table, or the actor cannot be spawned (the original dereferences
/// the null actor).
#[doc(alias = "chcrate_entrypoint_3")]
pub fn spawn_content<W: CratesServices>(world: &mut W, words: &[u32]) {
    let point = Vec3 {
        x: words[0] as i32 as f32,
        y: words[1] as i32 as f32,
        z: words[2] as i32 as f32,
    };
    let yaw = words[3] as i32;
    let content = words[4] as i32;
    match content {
        0x33..=0x38 | 0x3A | 0x3B => {
            let id = content_actor(world, content);
            let dropped = spawn_at_point(world, id, &point, yaw)
                .expect("the crate's content could not be spawned");
            let this = world.actors_mut().get_mut(dropped);
            this.behaviour.set_placement_value(DROPPED_VARIANT);
            this.territory.set_cutscene_only(true);
        }
        HONEYCOMB_CONTENT if world.collected_state(HONEYCOMB) == 0 => {
            world.spawn_collectible(HONEYCOMB, Some(&point), HONEYCOMB_MODE, None);
        }
        _ => {}
    }
}
