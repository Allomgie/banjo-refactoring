//! The boulders Bill Drill breaks (`overlays/ch/billdrillboulder.c`, overlay `chbilldrillboulder`):
//! three kinds (the small, the big and the reward boulder). Drilled or shot, a boulder shakes, sets
//! off the exploder and, when the exploder answers, scatters rubble and sets its flag; the reward
//! boulder gives a collectible or defers a bounced spawn, and the first boulder throws the player
//! back and starts a pod shot.
//!
//! The module also holds [`BillDrillServices`], the narrow trait of the four Bill Drill modules
//! ([`bill_drill_plate`](super::bill_drill_plate), [`dirt_pile`](super::dirt_pile),
//! [`heggy_split_up_cover`](super::heggy_split_up_cover)): one method per callee that leaves the
//! content, on top of the breakables' library trait.
//!
//! | Original | Rust |
//! |---|---|
//! | `chbilldrillboulder_entrypoint_0` | [`small_info`] |
//! | `chbilldrillboulder_entrypoint_1` | [`big_info`] |
//! | `chbilldrillboulder_entrypoint_2` | [`reward_info`] |
//! | `func_80800024_chbilldrillboulder` | [`broken`] |
//! | `func_8080026C_chbilldrillboulder` | [`update`] |
//! | `func_808002C4_chbilldrillboulder` | [`first_update`] |
//! | `func_808003F0_chbilldrillboulder` | [`on_message`] |
//! | `func_808004D4_chbilldrillboulder` | [`boulder_flag`] |

use super::breakables::BreakServices;
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindEntry};
use bt_core::math::vec3::{Vec3, add_assign_xz_direction, copy};
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::deferred::{DeferredHook, SpawnAt};
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::kit::find::first_of_id;
use bt_game_core::actors::framework::markers::{MarkerId, set_collidable};
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::props::node::NodePropRef;
use bt_game_core::actors::framework::world::{ParticleScriptRef, SoundScriptRef};
use bt_game_core::actors::player::PlayerSlot;
use bt_game_core::actors::player::state_machine::requests::{
    DEFAULT_THROW_FALL, DEFAULT_THROW_SPEED,
};
use bt_game_core::collectibles::{CollectibleCategory, CollectibleRef};
use bt_game_core::subsystems::camera::pod::PodFlags;
use bt_game_core::subsystems::effects::exploder::kind::ExploderOptions;
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::manager::MapId;
use bt_game_core::world::spatial::{SurfaceFlags, TriangleHit};
use bt_render::particles::manager::EmitterId;

/// The kind of the reward boulder (its actor id): it hides a collectible.
pub const REWARD_BOULDER: ActorId = ActorId(0x3CF);
/// The kind of the big boulder, whose rubble is bigger.
pub const BIG_BOULDER: ActorId = ActorId(0x322);
/// The kind of the small boulder.
pub const SMALL_BOULDER: ActorId = ActorId(0x10F);

/// The flag of the boulder with the placement value 0x33; the flag of a boulder is this plus its
/// placement value less 0x33.
const FIRST_FLAG: u16 = 0x514;
/// How many boulders have a flag.
const FLAG_COUNT: i32 = 0x1E;
/// The first placement value of the boulders with a flag.
const FIRST_PLACEMENT: i32 = 0x33;

/// The boulder whose breaking throws the player back (its flag).
const FIRST_BOULDER: GameFlag = GameFlag(0x514);
/// The flag that remembers the first boulder's shot was seen.
const FIRST_BOULDER_SEEN: GameFlag = GameFlag(0x5B);
/// The kind of the actor whose marker the first boulder's pod shot tracks.
const FIRST_BOULDER_CAMERA: i32 = 0x117;
/// The node camera of that shot.
const FIRST_BOULDER_SHOT: i32 = 0x1D;
/// How far, along its yaw less [`THROW_TURN`], the first boulder throws the player from.
const THROW_DISTANCE: f32 = 450.0;
const THROW_TURN: f32 = 70.0;

/// The placement values of the reward boulder and the item each hides: the number of a Cheato page
/// (0x33) or of an empty honeycomb (0x38) found as a prop, or the kind of a bounced spawn.
const PAGE_VARIANT: u32 = 0x33;
const HONEYCOMB_VARIANT: u32 = 0x38;
const BOUNCED_KINDS: [(u32, u16); 4] = [(0x34, 2), (0x35, 0x15), (0x36, 0x16), (0x37, 0x17)];
/// The prop that holds the number of the page (0x201) or of the honeycomb (0x1F7).
const PAGE_PROP: i32 = 0x201;
const HONEYCOMB_PROP: i32 = 0x1F7;
/// How many of the item's category the original asks about: the category numbers (4: Cheato pages,
/// 2: empty honeycombs).
const PAGE_CATEGORY: CollectibleCategory = CollectibleCategory::CHEATO_PAGES;
const HONEYCOMB_CATEGORY: CollectibleCategory = CollectibleCategory::EMPTY_HONEYCOMBS;

/// The state a drilled boulder is in while it is struck.
const STRUCK_STATE: u32 = 2;
/// The animation a drilled boulder starts.
const STRUCK_ANIMATION: AnimationIndex = AnimationIndex(2);
/// The options of the explosion.
const EXPLOSION: ExploderOptions = ExploderOptions(2);
/// How much a boulder shakes while it is drilled.
const SHAKE: i32 = 11;
/// What a bounced spawn is half of: the reward's rise above the boulder, in model heights.
const REWARD_RISE: f32 = 0.5;

/// What the Bill Drill modules reach of the rest of the game besides the breakables' services: one
/// method per callee that leaves the content, with the original's name in its documentation.
///
/// A callee whose port item needs nothing but the framework (`set_collidable`, `clear_prop_flag`,
/// `set_prop_flag`, `spawn_at_point`, `send_to_actor_id`, `MessageReplies::set_vector`,
/// `Actor::set_active`, `first_of_id`, `actors_of_id`, `nearest_to_point`, the tracked actor) is
/// not a service: the kinds call it directly and the specifications let its original run.
pub trait BillDrillServices: BreakServices {
    /// Whether the player behind a marker is drilling the actor
    /// (`_subaddieDll_entrypoint_5`; `kit::util::is_drilled_by`, `ActorWorld + PlayerWorld`).
    fn is_drilled_by(&mut self, actor: ActorIndex, other: MarkerId) -> bool;

    /// False, after shaking the actor, while the main player drills it
    /// (`_subaddieDll_entrypoint_6`; `kit::util::shake_if_drilled`, `ActorWorld + PlayerWorld +
    /// PartyWorld + EngineWorld`).
    fn shake_if_drilled(&mut self, actor: ActorIndex, amount: i32) -> bool;

    /// Starts the animation of a state (`func_80101FDC`; `animation::playback::start_animation`,
    /// `AnimationWorld + EngineWorld`).
    fn start_animation(&mut self, actor: ActorIndex, index: AnimationIndex);

    /// The scaled height of the actor's model (`func_80103EF4`; `metrics::scaled_model_height`,
    /// `ActorWorld + ModelWorld`).
    fn scaled_model_height(&mut self, actor: ActorIndex) -> f32;

    /// The first node prop of an id, nearest to an actor (`_gccubesearch_entrypoint_0`;
    /// `GridWorld::first_prop_with_id_near_actor`).
    fn first_prop_near_actor(&mut self, id: i32, actor: ActorIndex) -> Option<NodePropRef>;

    /// Whether an item has been spawned (`func_800D0A9C`; `CollectiblesWorld::is_spawned`).
    fn is_spawned(&mut self, item: CollectibleRef) -> bool;

    /// Spawns an item through the deferred calls (`func_800D1000`;
    /// `CollectiblesWorld::spawn_collectible`).
    fn spawn_collectible(
        &mut self,
        item: CollectibleRef,
        position: Option<&Vec3>,
        mode: u32,
        parent: Option<MarkerId>,
    );

    /// Queues a call of a hook with words after the actor loop (`chbaddiesetup_entrypoint_4`;
    /// `DeferredCalls::push` behind `DeferredWorld::deferred_mut`).
    fn defer_call(&mut self, hook: DeferredHook<Self>, words: &[u32])
    where
        Self: Sized;

    /// Spawns an actor through the bounce (`chbaddiesetup_entrypoint_9`;
    /// `deferred::spawn_bounced`, `PhysicsWorld`).
    fn spawn_bounced(&mut self, spawn: &SpawnAt);

    /// The main player's slot's input is frozen or freed (`func_800F7F98`;
    /// `PlayerWorld::set_input_frozen_of`).
    fn set_input_frozen_of(&mut self, player: PlayerSlot, frozen: bool);

    /// Throws a player away from a point (`func_800F77E8`; `state_machine::requests::throw_from`,
    /// `SendBounds`).
    fn throw_from(
        &mut self,
        player: PlayerSlot,
        point: &Vec3,
        speed: f32,
        fall: f32,
        hard: bool,
    ) -> bool;

    /// Enters the main camera's pod with a fixed camera (`_capod_entrypoint_21`;
    /// `pod::main_enter_pod_with_fixed_camera`, `PodWorld`).
    fn main_enter_pod_with_fixed_camera(
        &mut self,
        track: Option<MarkerId>,
        target: Option<MarkerId>,
        node: i32,
        flags: PodFlags,
    ) -> bool;

    /// Fetches the actor's data block `slot`, whose typed state is then read from the actor's
    /// `local_data` (`func_80100094`; as the cannon's `fetch_data_block`: the block is memory the
    /// oracle's case owns).
    fn fetch_data_block(&mut self, actor: ActorIndex, slot: usize);

    /// The time of the last frame in seconds (`func_800D8FF8`; `FrameTime::delta`, reached
    /// through `EngineWorld::frame_time`).
    fn frame_delta(&mut self) -> f32;

    /// Counts a timer down by the time step; true when it has run out (`func_800D9078`;
    /// `FrameTime::step_timer`).
    fn step_timer(&mut self, timer: &mut f32) -> bool;

    /// As [`step_timer`](Self::step_timer); a timer that is not positive is set to zero and has
    /// run out (`func_800D90A4`; `FrameTime::step_timer_or_expire`).
    fn step_timer_or_expire(&mut self, timer: &mut f32) -> bool;

    /// Whether a random draw falls below a probability (`func_800DC298`; `Rng::chance`,
    /// `EngineWorld::rng_mut`).
    fn chance(&mut self, probability: f32) -> bool;

    /// A random integer from `low` up to, not including, `high` (`func_800DC128`;
    /// `Rng::next_int_in`).
    fn next_int_in(&mut self, low: i32, high: i32) -> i32;

    /// The next word of the random sequence (`func_800DC090`; `Rng::next_u32`).
    fn next_u32(&mut self) -> u32;

    /// Restarts the primary random sequence from a seed (`func_800DC324`;
    /// `Rng::set_primary_seed`).
    fn set_primary_seed(&mut self, seed: u32);

    /// Takes an actor out of the cube grid (`_subaddieDll_entrypoint_0`; `kit::util::leave_cube_grid`,
    /// `ActorWorld + PhysicsWorld + SpatialWorld + TriggerWorld + EngineWorld`).
    fn leave_cube_grid(&mut self, actor: ActorIndex);

    /// Sets the yaw of the next thrown object (`_chbounce_entrypoint_3`; `BounceState::set_yaw`).
    fn set_bounce_yaw(&mut self, yaw: f32);

    /// Starts the bounce of a row for an actor (`_chbounce_entrypoint_5`;
    /// `physics::bounce::start_bounce`, `BounceEnv`).
    fn start_bounce(&mut self, row: usize, actor: ActorIndex);

    /// Starts a cutscene of a map (`_glcutDll_entrypoint_6`; `cutscene::director::start_cutscene`,
    /// `DirectorBounds`).
    fn start_cutscene(&mut self, map: MapId, cutscene: i32);

    /// Whether a cutscene is running (`_glcutDll_entrypoint_19`;
    /// `cutscene::director::cutscene_runs`).
    fn cutscene_runs(&mut self, cutscene: i32) -> bool;

    /// Starts a music track (`func_800FC660`).
    fn start_track(&mut self, track: i32);

    /// Looks for the triangle a segment hits, shortening it (`func_800C6A7C`;
    /// `collision::segment_hit`, `CollisionEnv`).
    fn segment_hit(
        &mut self,
        from: &Vec3,
        to: &mut Vec3,
        normal: &mut Vec3,
        skip: SurfaceFlags,
    ) -> Option<TriangleHit>;

    /// As [`segment_hit`](Self::segment_hit), on the map alone (`func_800BEF00`;
    /// `map_query::map_segment_hit`, `MapQueryWorld`).
    fn map_segment_hit(
        &mut self,
        from: &Vec3,
        to: &mut Vec3,
        normal: &mut Vec3,
        skip: SurfaceFlags,
    ) -> Option<TriangleHit>;

    /// The node props of an id, at most `limit` (`_gccubesearch_entrypoint_9`;
    /// `GridWorld::props_with_id`).
    fn props_with_id(&mut self, id: i32, limit: usize) -> Vec<NodePropRef>;

    /// As [`spawn_collectible`](Self::spawn_collectible), at once; the new actor's marker
    /// (`func_800D10D4`; `CollectiblesWorld::spawn_collectible_now`).
    fn spawn_collectible_now(
        &mut self,
        item: CollectibleRef,
        position: Option<&Vec3>,
        mode: u32,
        parent: Option<MarkerId>,
    ) -> Option<MarkerId>;

    /// 1 if an item is collected, 0 if not, -1 if it has no flag (`func_800D0B68`;
    /// `CollectiblesWorld::collected_state`).
    fn collected_state(&mut self, item: CollectibleRef) -> i32;

    /// The radius of the actor's model times its scale (`func_80103EAC`;
    /// `metrics::scaled_model_radius`, `ActorWorld + ModelWorld`).
    fn scaled_model_radius(&mut self, actor: ActorIndex) -> f32;

    /// Queues the delivery of a message to an actor after the actor loop (`func_80108B04`;
    /// `spawn::defer_message`, `DeferredWorld`).
    fn defer_message(&mut self, actor: ActorIndex, argument: u32);

    /// Starts the explosion of a skeleton at a point (`_chskeletonexplode_entrypoint_7`;
    /// `skeleton::explode_skeleton_at`, `ExploderBounds`).
    fn explode_skeleton_at(&mut self, actor: ActorIndex, position: &Vec3);

    /// Sets the value of a section of the exploding skeleton (`_chskeletonexplode_entrypoint_3`;
    /// `skeleton::set_skeleton_section`).
    fn set_skeleton_section(&mut self, actor: ActorIndex, index: i32, value: i32);

    /// The draw set-up every actor's pre-draw message starts with (`func_801015D0`;
    /// `model_draw::standard_pre_draw`, `DrawWorld`).
    fn standard_pre_draw(&mut self, actor: ActorIndex);

    /// Plays a packed sound at a position, muffled underwater, unless the listener is farther
    /// than the far distance (`func_800C4140`; `SoundWorld::play_packed_positional_sound`).
    fn play_packed_positional_sound(
        &mut self,
        packed_sound: i32,
        position: &Vec3,
        packed_distances: i32,
    );
}

/// The boulders' ROM content.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoulderData {
    /// `D_80800618_chbilldrillboulder`: the particles of the small boulders' rubble.
    pub small_rubble: ParticleScriptRef,
    /// `D_80800684_chbilldrillboulder`: the particles of the big boulder's rubble.
    pub big_rubble: ParticleScriptRef,
    /// `D_808006F0_chbilldrillboulder`: the sound of the breaking.
    pub sound: SoundScriptRef,
}

/// The small boulder's entry for the registry.
pub fn small_entry<W: BillDrillServices>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(485, 0x80800540),
        info: small_info::<W>,
    }
}

/// The big boulder's entry for the registry.
pub fn big_entry<W: BillDrillServices>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(485, 0x80800588),
        info: big_info::<W>,
    }
}

/// The reward boulder's entry for the registry.
pub fn reward_entry<W: BillDrillServices>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(485, 0x808005D0),
        info: reward_info::<W>,
    }
}

/// The hooks the three boulders share.
fn info<W: BillDrillServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W> as ActorHook<W>),
        first_update: Some(first_update::<W> as ActorHook<W>),
        on_message: Some(on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The small boulder's descriptor: the hooks of this module.
#[doc(alias = "chbilldrillboulder_entrypoint_0")]
pub fn small_info<W: BillDrillServices>() -> ActorInfo<W> {
    info()
}

/// The big boulder's descriptor: the hooks of this module.
#[doc(alias = "chbilldrillboulder_entrypoint_1")]
pub fn big_info<W: BillDrillServices>() -> ActorInfo<W> {
    info()
}

/// The reward boulder's descriptor: the hooks of this module.
#[doc(alias = "chbilldrillboulder_entrypoint_2")]
pub fn reward_info<W: BillDrillServices>() -> ActorInfo<W> {
    info()
}

/// The boulder's flag: 0x514 plus its placement value less 0x33; none for the reward boulder and
/// for a placement value outside the thirty.
#[doc(alias = "func_808004D4_chbilldrillboulder")]
pub fn boulder_flag<W: BillDrillServices>(world: &W, actor: ActorIndex) -> Option<GameFlag> {
    let this = world.actors().get(actor);
    if this.ids.actor_id() == REWARD_BOULDER {
        return None;
    }
    let index = this.behaviour.placement_value() as i32 - FIRST_PLACEMENT;
    (0..FLAG_COUNT)
        .contains(&index)
        .then(|| GameFlag(FIRST_FLAG + index as u16))
}

/// A boulder whose flag is set is removed at load; the reward boulder takes the number of its item
/// from the prop near it and is removed when the item is spawned already.
///
/// # Panics
///
/// If a reward boulder of the page or the honeycomb finds no prop of its item (the original
/// reads through a null pointer).
#[doc(alias = "func_808002C4_chbilldrillboulder")]
pub fn first_update<W: BillDrillServices>(world: &mut W, actor: ActorIndex) {
    let flag = boulder_flag(world, actor);
    if let Some(flag) = flag
        && world.progress_flag(flag)
    {
        world.mark_for_deletion(actor);
        return;
    }
    let this = world.actors().get(actor);
    if this.ids.actor_id() != REWARD_BOULDER {
        return;
    }
    let (prop, category) = match this.behaviour.placement_value() {
        PAGE_VARIANT => (PAGE_PROP, PAGE_CATEGORY),
        HONEYCOMB_VARIANT => (HONEYCOMB_PROP, HONEYCOMB_CATEGORY),
        _ => return,
    };
    let prop = world
        .first_prop_near_actor(prop, actor)
        .expect("a reward boulder has a prop of its item (the original reads through null)");
    let number = world.framework().props.node(prop).parameter.high();
    world.actors_mut().get_mut(actor).ids.set_kind_value(number);
    let item = CollectibleRef {
        index: world.actors().get(actor).ids.kind_value(),
        category,
    };
    if world.is_spawned(item) {
        world.mark_for_deletion(actor);
    }
}

/// A drilled boulder shakes; when the drill leaves it, it explodes.
#[doc(alias = "func_8080026C_chbilldrillboulder")]
pub fn update<W: BillDrillServices>(world: &mut W, actor: ActorIndex) {
    if world.actors().get(actor).territory.kind_state() != STRUCK_STATE {
        return;
    }
    if world.shake_if_drilled(actor, SHAKE) {
        set_collidable(world, actor, false);
        let position = world.actors().get(actor).position;
        world.explode(actor, &position, EXPLOSION);
    }
}

/// The boulders' messages: a drill starts it, a shot or the end of the drilling sets off the
/// exploder, and the exploder's answer breaks it.
#[doc(alias = "func_808003F0_chbilldrillboulder")]
pub fn on_message<W: BillDrillServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::STRUCK => {
            if world.actors().get(actor).territory.kind_state() != STRUCK_STATE
                && world.is_drilled_by(actor, MarkerId(argument as u8))
            {
                let this = world.actors_mut().get_mut(actor);
                this.lifecycle.set_kind_latch(true);
                this.set_active(true);
                world.start_animation(actor, STRUCK_ANIMATION);
            }
        }
        Message::SHOT => {
            set_collidable(world, actor, false);
            let position = world.actors().get(actor).position;
            world.explode(actor, &position, EXPLOSION);
        }
        Message::EXPLODED => {
            broken(world, actor);
            world.mark_for_deletion(actor);
        }
        _ => return 0,
    }
    1
}

/// The boulder breaks: rubble and sound, its flag, and what it hides.
///
/// # Panics
///
/// If the first boulder breaks while no actor of the kind of its camera exists (the original
/// reads through null).
#[doc(alias = "func_80800024_chbilldrillboulder")]
pub fn broken<W: BillDrillServices>(world: &mut W, actor: ActorIndex) {
    let flag = boulder_flag(world, actor);
    let (position, scale, id, yaw, drilled) = {
        let this = world.actors().get(actor);
        (
            this.position,
            this.scale,
            this.ids.actor_id(),
            this.rotation.y,
            this.lifecycle.kind_latch(),
        )
    };
    let (small, big, sound) = {
        let data = &world.content().interactables.bill_drill_boulder;
        (data.small_rubble, data.big_rubble, data.sound)
    };
    let rubble = if id == BIG_BOULDER { big } else { small };
    world.run_particle_script(
        EmitterId::default(),
        Some(&position),
        Some(&position),
        scale,
        rubble,
    );
    world.play_one_shot(actor, &position, sound);
    if let Some(flag) = flag {
        world.set_progress_flag(flag);
        if flag == FIRST_BOULDER {
            throw_player_back(world, actor, &position, yaw, drilled);
        }
    }
    if id == REWARD_BOULDER {
        reward(world, actor, &position);
    }
}

/// The first boulder: when it was drilled, the player is thrown back; then the pod shot starts.
fn throw_player_back<W: BillDrillServices>(
    world: &mut W,
    _actor: ActorIndex,
    position: &Vec3,
    yaw: f32,
    drilled: bool,
) {
    if drilled {
        let player = world.main_player();
        let mut point = Vec3::ZERO;
        copy(&mut point, position);
        add_assign_xz_direction(&mut point, yaw - THROW_TURN, THROW_DISTANCE);
        world.throw_from(
            player,
            &point,
            DEFAULT_THROW_SPEED,
            DEFAULT_THROW_FALL,
            false,
        );
    }
    let player = world.main_player();
    world.set_input_frozen_of(player, true);
    let (camera, _) = first_of_id(world.framework(), FIRST_BOULDER_CAMERA)
        .expect("the first boulder's camera actor exists (the original reads through null)");
    let marker = world.actors().get(camera).marker;
    world.main_enter_pod_with_fixed_camera(marker, None, FIRST_BOULDER_SHOT, PodFlags(0));
    world.set_progress_flag(FIRST_BOULDER_SEEN);
}

/// The reward boulder gives its item: a collectible at once, or a bounced spawn deferred.
fn reward<W: BillDrillServices>(world: &mut W, actor: ActorIndex, position: &Vec3) {
    let variant = world.actors().get(actor).behaviour.placement_value();
    let index = world.actors().get(actor).ids.kind_value();
    match variant {
        PAGE_VARIANT => {
            let item = CollectibleRef {
                index,
                category: PAGE_CATEGORY,
            };
            world.spawn_collectible(item, Some(position), 0, None);
        }
        HONEYCOMB_VARIANT => {
            let item = CollectibleRef {
                index,
                category: HONEYCOMB_CATEGORY,
            };
            world.spawn_collectible(item, Some(position), 0, None);
        }
        _ => {
            let Some(&(_, kind)) = BOUNCED_KINDS.iter().find(|(v, _)| *v == variant) else {
                return;
            };
            let mut point = Vec3::ZERO;
            copy(&mut point, position);
            point.y += REWARD_RISE * world.scaled_model_height(actor);
            world.defer_call(
                spawn_bounced_call::<W>,
                &[
                    u32::from(kind),
                    point.x.to_bits(),
                    point.y.to_bits(),
                    point.z.to_bits(),
                ],
            );
        }
    }
}

/// The deferred call of the reward's bounced spawn: its four words are the kind and the point's
/// bits.
fn spawn_bounced_call<W: BillDrillServices>(world: &mut W, words: &[u32]) {
    world.spawn_bounced(&bounced_spawn(words));
}

/// The spawn of the four words of the deferred call.
fn bounced_spawn(words: &[u32]) -> SpawnAt {
    SpawnAt {
        actor_id: ActorId(words[0] as u16),
        position: Vec3 {
            x: f32::from_bits(words[1]),
            y: f32::from_bits(words[2]),
            z: f32::from_bits(words[3]),
        },
    }
}

/// The eight kinds of the unit with the actor id each is registered under (the positions of
/// their getters in the original's table, `ge/markersDll.c`).
pub fn bill_drill_kinds<W: BillDrillServices>() -> Vec<(ActorId, KindEntry<W>)> {
    use super::{bill_drill_plate as plate, dirt_pile, heggy_split_up_cover as cover};
    vec![
        (SMALL_BOULDER, small_entry()),
        (BIG_BOULDER, big_entry()),
        (REWARD_BOULDER, reward_entry()),
        (plate::BOLT, plate::bolt_entry()),
        (plate::PLATE, plate::plate_entry()),
        (plate::COVER, plate::cover_entry()),
        (dirt_pile::DIRT_PILE, dirt_pile::entry()),
        (cover::SPLIT_UP_COVER, cover::entry()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The words of the deferred call are the actor id and the three bits of the point, in order.
    #[test]
    fn the_bounced_spawn_reads_its_words_in_order() {
        let spawn = bounced_spawn(&[
            0x1_0035,
            1.5_f32.to_bits(),
            (-2.0_f32).to_bits(),
            300.0_f32.to_bits(),
        ]);
        assert_eq!(spawn.actor_id, ActorId(0x35));
        assert_eq!(
            spawn.position,
            Vec3 {
                x: 1.5,
                y: -2.0,
                z: 300.0
            }
        );
    }
}
