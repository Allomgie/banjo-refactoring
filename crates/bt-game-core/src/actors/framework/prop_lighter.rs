//! The prop lighter, a kind that lives in the framework (`overlays/ch/proplighter.c`):
//! wave 4a, group 2 (`props.md`, F110 to F112). `bt_game` registers its
//! [`info`].
//!
//! The kind turns a model prop of the cube grid into an actor. Its first
//! update searches the nearest cube prop of kind 2 within 500 units of the
//! actor; if there is one, the actor takes over the prop's position, yaw,
//! pitch, model and scale, copies its own lighting options onto itself,
//! probes the floor ahead and, failing that, below, and makes its marker's
//! prop solid; the prop is marked replaced and not enabled. Without a prop
//! the actor marks itself for deletion.
//!
//! | Original | Port |
//! |---|---|
//! | `chproplighter_entrypoint_0` | [`info`] |
//! | `func_8080000C_chproplighter` | [`first_update`] |
//! | `func_8080017C_chproplighter` | [`update`] |
//!
//! - **\[E\]** The descriptor ([`info`]) holds the kind's hooks; its data (the
//!   ids, the model, the flags) is initialised data of the overlay and the
//!   registry's, hence ROM content that `bt_game`'s registration fills in
//!   (Q-g2-22, option a; the shadow kind does the same). The hooks are the
//!   update ([`update`], empty), the alternative update (the path follower's),
//!   the standard draw (`func_80101870`), the first update and the generic
//!   spawn hook (`func_80107C2C`).
//! - **\[E\]** `func_8080017C_chproplighter` is declared with an `int`
//!   result and has no body; nothing reads the result. The port returns
//!   nothing.
//! - **\[A\]** The search's cube output (`gccubesearch_16` stores the cube and
//!   the prop) is unused by the function; the port takes the prop.
//! - **\[E\]** The bridge: the kind makes its marker's prop solid through
//!   `markers::set_prop_flag` (`func_8010A63C`), which still reaches the prop
//!   through `PendingFramework::cube_prop_mut`; the coordinator switches that
//!   at integration.

use super::array::ActorIndex;
use super::body::sync_marker_rotation;
use super::floor::{probe_floor, probe_floor_ahead};
use super::kind::ActorInfo;
use super::markers::set_prop_flag;
use super::model::set_model;
use super::model_draw::{DrawWorld, set_standard_draw};
use super::props::tables::prop_model;
use super::resources::ResourceWorld;
use super::spawn::{construct_from_argument, copy_lighting_options};
use super::world::{ManagerWorld, PathWorld, SpatialWorld, TriggerWorld};
use bt_core::math::trig::normalize_degrees;
use bt_core::math::vec3::{IntVec3, float_to_int, short_to_float};

/// The kind of cube prop the lighter replaces (the search's kind argument).
const REPLACED_PROP_KIND: i32 = 2;

/// How far from the actor the lighter looks for a prop.
const SEARCH_RADIUS: i32 = 500;

/// The animation the lighter's model is set with: none.
const NO_ANIMATION: u16 = 0;

/// What the prop lighter's hooks reach: the draw, the manager, the path
/// followers and the sync with the marker.
pub trait PropLighterWorld: DrawWorld + ManagerWorld + PathWorld + TriggerWorld {}

impl<W> PropLighterWorld for W where W: DrawWorld + ManagerWorld + PathWorld + TriggerWorld {}

/// The descriptor of the prop lighter: its hooks (`chproplighter_entrypoint_0`
/// hands out the original's descriptor, whose data is ROM content, see the
/// module's \[E\]).
#[doc(alias = "chproplighter_entrypoint_0")]
pub fn info<W: PropLighterWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W>),
        alternative_update: Some(follow_path::<W>),
        draw: Some(set_standard_draw::<W>),
        first_update: Some(first_update::<W>),
        spawn: Some(construct_from_argument::<W>),
        ..ActorInfo::default()
    }
}

/// The lighter's alternative update: it follows its path like any actor
/// (`func_80105834` of the descriptor, [`PathWorld::follow_path`]).
fn follow_path<W: PathWorld>(world: &mut W, actor: ActorIndex) {
    world.follow_path(actor);
}

/// The prop lighter's first update: takes over the nearest cube prop of kind
/// 2 within 500 units, or marks the actor for deletion if there is none.
///
/// The steps, in order: the actor's position is converted to whole units (the
/// only step that can stop the game, before any store); the prop is searched;
/// the prop is marked replaced and not enabled; the actor takes the prop's
/// position, its yaw and pitch (the prop's bytes doubled, wrapped into
/// `[0, 360]`), its model (the type's entry of the model table, no animation)
/// and its scale (the prop's percentage over a hundred); the actor's marker
/// follows ([`sync_marker_rotation`]); the actor's lighting options are copied
/// onto itself; the floor is probed ahead, and below if that hits nothing;
/// the marker's prop is made solid.
///
/// # Panics
///
/// If the actor's position does not fit whole units (the console stops
/// there), the prop's type lies beyond the model table, the actor has no
/// marker or no marker prop, and as the callees.
#[doc(alias = "func_8080000C_chproplighter")]
pub fn first_update<W>(world: &mut W, actor: ActorIndex)
where
    W: ResourceWorld + SpatialWorld + TriggerWorld,
{
    let mut search_position = IntVec3::default();
    float_to_int(&mut search_position, &world.actors().get(actor).position);
    let Some((_cube, found)) =
        world.nearest_prop(&search_position, REPLACED_PROP_KIND, SEARCH_RADIUS)
    else {
        world.framework_mut().mark_for_deletion(actor);
        return;
    };
    world.framework_mut().props.update_prop(found, |prop| {
        prop.flags.set_replaced(true);
        prop.flags.set_enabled(false);
    });
    let prop = world.framework().props.prop(found);
    let this = world.actors_mut().get_mut(actor);
    short_to_float(&mut this.position, &prop.position);
    this.rotation.y = normalize_degrees(2.0 * f32::from(prop.model_yaw()));
    this.rotation.x = normalize_degrees(2.0 * f32::from(prop.model_pitch()));
    let model = prop_model(&world.framework().props.tables.models, &prop);
    set_model(world, actor, model as u16, NO_ANIMATION);
    let scale = f32::from(prop.flags.model_scale_percent()) * 0.01;
    world.actors_mut().get_mut(actor).set_scale(scale);
    sync_marker_rotation(world, actor);
    copy_lighting_options(world, actor, actor);
    if !probe_floor_ahead(world, actor) {
        probe_floor(world, actor);
    }
    set_prop_flag(world, actor);
}

/// The prop lighter's update: nothing to do
/// (`func_8080017C_chproplighter`, an empty function).
#[doc(alias = "func_8080017C_chproplighter")]
pub fn update<W>(_world: &mut W, _actor: ActorIndex) {}
