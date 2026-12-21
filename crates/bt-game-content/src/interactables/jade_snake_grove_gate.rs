//! The gate to Jade Snake Grove in Mayahem Temple (`overlays/ch/gate1doors.c`, overlay
//! `chgate1doors`): two leaves that find each other. A hit on either sets the gate's flag and
//! makes both swing open in a burst of debris; once the flag is set they stay open.
//!
//! The leaves are the author's names for the two kinds (Q-5a1-11): the left leaf (0x128) and the
//! right leaf (0x129), as seen from the main area. Their update functions are copies that
//! differ; they share the first update's shape ([`leaf_first_update`]) and the debris
//! ([`throw_debris`]).
//!
//! | Original | Rust |
//! |---|---|
//! | `chgate1doors_entrypoint_0` | [`left_leaf_info`] |
//! | `chgate1doors_entrypoint_1` | [`right_leaf_info`] |
//! | `func_80800000_chgate1doors` | [`leaf_on_message`] |
//! | `func_808000A4_chgate1doors` | [`left_leaf_first_update`] |
//! | `func_80800128_chgate1doors` | [`left_leaf_update`] |
//! | `func_808002B0_chgate1doors` | [`right_leaf_first_update`] |
//! | `func_80800334_chgate1doors` | [`right_leaf_update`] |

use crate::actor_ids::{JADE_SNAKE_GROVE_GATE_LEFT_LEAF, JADE_SNAKE_GROVE_GATE_RIGHT_LEAF};
use crate::interactables::door::{DoorKindsWorld, DoorWorld};
use crate::interactables::kind_data;
use bt_core::math::vec3::{Vec3, add_assign, set_xz_direction};
use bt_game_core::actors::framework::animation::playback::{AnimationIndex, start_animation};
use bt_game_core::actors::framework::draw::DrawHook;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook, SpawnHook};
use bt_game_core::actors::framework::kit::audio::{
    SoundDesc, play_one_shot, stop_loop_sound, update_loop_sound,
};
use bt_game_core::actors::framework::markers::set_collidable;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::model_draw::set_standard_draw;
use bt_game_core::actors::framework::spawn::construct_from_argument;
use bt_game_core::actors::framework::{ActorIndex, ActorInfo, KindEntry};
use bt_game_core::subsystems::effects::DebrisColumn;
use bt_game_core::subsystems::paths::follower::follow_path;
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::manager::ManagerWorld;

/// What the gate's leaves reach of the game: the door library's bundle, what the standard hooks
/// of their descriptors reach, and the effects' debris.
pub trait JadeSnakeGroveGateServices: DoorWorld + ManagerWorld {
    /// Spawns a column of debris above a base point (`func_80109748`;
    /// `effects::spawn_debris_column`, `EngineWorld + ParticleWorld + EffectTablesQuery`).
    fn spawn_debris_column(&mut self, base: &Vec3, column: DebrisColumn);

    /// Makes the actor active everywhere (`_subaddieDll_entrypoint_4(actor, 1)`;
    /// `kit::util::reset_activity_radius`, `ActorWorld`).
    fn reset_activity_radius_everywhere(&mut self, actor: ActorIndex);

    /// The nearest live actor of an id to a point (`_subaddiefind_entrypoint_0`;
    /// `kit::find::nearest_to_point`, `Framework`).
    fn nearest_actor_of(&mut self, point: &Vec3, id: ActorId) -> Option<ActorIndex>;
}

/// The flag that says the gate was hit.
const GATE_OPEN: GameFlag = GameFlag(0xB1);

/// The leaves' states: shut, swinging, open.
const LEAF_SHUT: u32 = 1;
const LEAF_SWINGING: u32 = 2;
const LEAF_OPEN: u32 = 3;

/// The animations the leaves start (the original starts them by the number of the state).
const SWINGING_ANIMATION: AnimationIndex = AnimationIndex(2);
const OPEN_ANIMATION: AnimationIndex = AnimationIndex(3);

/// The yaw each leaf has when it is open, and the yaw it turns to.
const LEFT_OPEN_YAW: f32 = 90.0;
const RIGHT_OPEN_YAW: f32 = -90.0;

/// How near the open yaw a leaf must be to stop, and how fast it turns in a frame.
const ARRIVAL_TOLERANCE: f32 = 2.0;
const TURN_STEP: f32 = 1.0;

/// How far from a leaf the debris is thrown, and the column it makes.
const DEBRIS_DISTANCE: f32 = 400.0;
const DEBRIS: DebrisColumn = DebrisColumn {
    count: 8,
    height_min: -40,
    height_max: 100,
    lifetime: 2.15,
    size: 180,
    growth_min: 60,
    growth_max: 80,
};
/// The turn the left leaf's debris is thrown behind it.
const LEFT_DEBRIS_TURN: f32 = -180.0;

/// The gate's ROM content: the left leaf's two sounds when it breaks open and the loop sound
/// while it swings.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct JadeSnakeGroveGateData {
    /// `D_80800480_chgate1doors`.
    pub first_sound: SoundDesc,
    /// `D_80800494_chgate1doors`.
    pub second_sound: SoundDesc,
    /// `D_808004A8_chgate1doors`.
    pub swing_loop: SoundDesc,
}

/// The kinds of the gate with the actor id each is registered under.
pub fn jade_snake_grove_gate_kinds<W: JadeSnakeGroveGateServices + DoorKindsWorld>()
-> Vec<(ActorId, KindEntry<W>)> {
    vec![
        (JADE_SNAKE_GROVE_GATE_LEFT_LEAF, left_leaf_entry()),
        (JADE_SNAKE_GROVE_GATE_RIGHT_LEAF, right_leaf_entry()),
    ]
}

/// The left leaf's entry for the registry.
pub fn left_leaf_entry<W: JadeSnakeGroveGateServices + DoorKindsWorld>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(487, 0x8080_04B8),
        info: left_leaf_info::<W>,
    }
}

/// The right leaf's entry for the registry.
pub fn right_leaf_entry<W: JadeSnakeGroveGateServices + DoorKindsWorld>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(487, 0x8080_0500),
        info: right_leaf_info::<W>,
    }
}

/// The left leaf's descriptor with the kind's hooks (the overlay's getter).
#[doc(alias = "chgate1doors_entrypoint_0")]
pub fn left_leaf_info<W: JadeSnakeGroveGateServices + DoorKindsWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(left_leaf_update::<W> as ActorHook<W>),
        alternative_update: Some(follow_path::<W> as ActorHook<W>),
        draw: Some(set_standard_draw::<W> as DrawHook<W>),
        first_update: Some(left_leaf_first_update::<W> as ActorHook<W>),
        spawn: Some(construct_from_argument::<W> as SpawnHook<W>),
        on_message: Some(leaf_on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The right leaf's descriptor with the kind's hooks (the overlay's getter).
#[doc(alias = "chgate1doors_entrypoint_1")]
pub fn right_leaf_info<W: JadeSnakeGroveGateServices + DoorKindsWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(right_leaf_update::<W> as ActorHook<W>),
        alternative_update: Some(follow_path::<W> as ActorHook<W>),
        draw: Some(set_standard_draw::<W> as DrawHook<W>),
        first_update: Some(right_leaf_first_update::<W> as ActorHook<W>),
        spawn: Some(construct_from_argument::<W> as SpawnHook<W>),
        on_message: Some(leaf_on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// A hit on either leaf wakes both (a leaf that is not swinging yet becomes active), makes them
/// non-solid and sets the gate's flag.
///
/// # Panics
///
/// If the leaf has no partner (the original reads through a null marker).
#[doc(alias = "func_80800000_chgate1doors")]
pub fn leaf_on_message<W: JadeSnakeGroveGateServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    if message != Message::SHOT {
        return 0;
    }
    let partner = world
        .actors()
        .get(actor)
        .partner
        .expect("a gate leaf has found its partner");
    let other = world.actor_of_marker(partner);
    for leaf in [actor, other] {
        let this = world.actors_mut().get_mut(leaf);
        if this.territory.kind_state() < LEAF_OPEN {
            this.set_active(true);
        }
    }
    set_collidable(world, actor, false);
    set_collidable(world, other, false);
    world.set_progress_flag(GATE_OPEN);
    1
}

/// The left leaf's first update: [`leaf_first_update`] with its open yaw, looking for the right.
#[doc(alias = "func_808000A4_chgate1doors")]
pub fn left_leaf_first_update<W: JadeSnakeGroveGateServices>(world: &mut W, actor: ActorIndex) {
    leaf_first_update(
        world,
        actor,
        LEFT_OPEN_YAW,
        JADE_SNAKE_GROVE_GATE_RIGHT_LEAF,
    );
}

/// The right leaf's first update: [`leaf_first_update`] with its open yaw, looking for the left.
#[doc(alias = "func_808002B0_chgate1doors")]
pub fn right_leaf_first_update<W: JadeSnakeGroveGateServices>(world: &mut W, actor: ActorIndex) {
    leaf_first_update(
        world,
        actor,
        RIGHT_OPEN_YAW,
        JADE_SNAKE_GROVE_GATE_LEFT_LEAF,
    );
}

/// With the gate's flag set the leaf is open from the start: turned, non-solid and in its open
/// state. Without it the leaf looks for the nearest leaf of the other kind and the two take each
/// other as their partner.
pub fn leaf_first_update<W: JadeSnakeGroveGateServices>(
    world: &mut W,
    actor: ActorIndex,
    open_yaw: f32,
    other: ActorId,
) {
    if world.progress_flag(GATE_OPEN) {
        world.actors_mut().get_mut(actor).rotation.y = open_yaw;
        set_collidable(world, actor, false);
        start_animation(world, actor, OPEN_ANIMATION);
        return;
    }
    let position = world.actors().get(actor).position;
    let found = world.nearest_actor_of(&position, other);
    if let Some(found) = found {
        let (mine, theirs) = (
            world.actors().get(actor).marker,
            world.actors().get(found).marker,
        );
        world.actors_mut().get_mut(found).partner = mine;
        world.actors_mut().get_mut(actor).partner = theirs;
    }
}

/// Throws the debris of the opening: a column at the point 400 units from the leaf along its
/// yaw turned by `yaw_offset`.
pub fn throw_debris<W: JadeSnakeGroveGateServices>(
    world: &mut W,
    actor: ActorIndex,
    yaw_offset: f32,
) {
    let this = world.actors().get(actor);
    let (yaw, position) = (this.rotation.y, this.position);
    let mut point = Vec3::ZERO;
    set_xz_direction(&mut point, yaw + yaw_offset, DEBRIS_DISTANCE);
    add_assign(&mut point, &position);
    world.spawn_debris_column(&point, DEBRIS);
}

/// The left leaf: shut it waits for the flag, then throws debris behind it with two sounds, takes
/// the whole map's reach and starts to swing; swinging it turns to its open yaw, with a loop
/// sound, and stays open.
#[doc(alias = "func_80800128_chgate1doors")]
pub fn left_leaf_update<W: JadeSnakeGroveGateServices>(world: &mut W, actor: ActorIndex) {
    match world.actors().get(actor).territory.kind_state() {
        LEAF_SHUT => {
            if world.progress_flag(GATE_OPEN) {
                throw_debris(world, actor, LEFT_DEBRIS_TURN);
                let position = world.actors().get(actor).position;
                let data = world.content().interactables.jade_snake_grove_gate;
                play_one_shot(world, actor, Some(&position), data.first_sound);
                play_one_shot(world, actor, Some(&position), data.second_sound);
                start_animation(world, actor, SWINGING_ANIMATION);
                world.reset_activity_radius_everywhere(actor);
                let this = world.actors_mut().get_mut(actor);
                this.behaviour.set_talk_latched(false);
                this.timer = 0.0;
            }
        }
        LEAF_SWINGING => {
            world.actors_mut().get_mut(actor).target_yaw = LEFT_OPEN_YAW;
            let position = world.actors().get(actor).position;
            let sound = world
                .content()
                .interactables
                .jade_snake_grove_gate
                .swing_loop;
            update_loop_sound(world, actor, &position, true, sound);
            if world.actors().get(actor).facing_target(ARRIVAL_TOLERANCE) {
                start_animation(world, actor, OPEN_ANIMATION);
                world.actors_mut().get_mut(actor).set_active(false);
                stop_loop_sound(world, actor);
                return;
            }
            world.actors_mut().get_mut(actor).turn_yaw_by(TURN_STEP);
        }
        _ => {}
    }
}

/// The right leaf: as the left without the sounds; it throws its debris in front of it and wakes
/// up to swing.
#[doc(alias = "func_80800334_chgate1doors")]
pub fn right_leaf_update<W: JadeSnakeGroveGateServices>(world: &mut W, actor: ActorIndex) {
    match world.actors().get(actor).territory.kind_state() {
        LEAF_SHUT => {
            if world.progress_flag(GATE_OPEN) {
                throw_debris(world, actor, 0.0);
                start_animation(world, actor, SWINGING_ANIMATION);
                world.actors_mut().get_mut(actor).set_active(true);
            }
        }
        LEAF_SWINGING => {
            let this = world.actors_mut().get_mut(actor);
            this.target_yaw = RIGHT_OPEN_YAW;
            if this.facing_target(ARRIVAL_TOLERANCE) {
                start_animation(world, actor, OPEN_ANIMATION);
                world.actors_mut().get_mut(actor).set_active(false);
            } else {
                world.actors_mut().get_mut(actor).turn_yaw_by(TURN_STEP);
            }
        }
        _ => {}
    }
}
