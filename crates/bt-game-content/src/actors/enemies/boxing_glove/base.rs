//! The base of a [boxing glove](super) (`overlays/ch/boxingglove.c`): it rises and sinks with its
//! glove, which sets its state and its timer, and hums while it moves.
//!
//! | Original | Rust |
//! |---|---|
//! | `chboxingglove_entrypoint_1` | [`info`] |
//! | `func_808001CC_chboxingglove` | [`update`] |
//! | `func_808002AC_chboxingglove` | [`first_update`] |

use super::state::{RISE, SINK};
use super::{BoxingGloveWorld, Home, MOVE_SECONDS, OVERLAY, timer_ran_out};
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindDataRef, KindEntry, local, local_mut};
use bt_core::math::scalar::remap_clamped;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId};
use bt_game_core::actors::framework::world::ActorWorld;

/// The descriptor of the base (`D_80800750_chboxingglove`).
pub const BASE_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_0750);
/// The base's actor id.
pub const BASE: ActorId = ActorId(0x36E);

/// How far below its home the base waits.
const DROP: f32 = 70.0;
/// The seconds before the first move; the glove sets the timer when it moves the base.
const FIRST_REST: f32 = 1.0;

/// The base's entry for the registry.
pub fn entry<W: BoxingGloveWorld>() -> KindEntry<W> {
    KindEntry {
        data: BASE_DATA,
        info: info::<W>,
    }
}

/// The base's descriptor: the hooks of this module.
#[doc(alias = "chboxingglove_entrypoint_1")]
pub fn info<W: BoxingGloveWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W> as ActorHook<W>),
        first_update: Some(first_update::<W> as ActorHook<W>),
        ..ActorInfo::default()
    }
}

/// The base of a glove.
///
/// # Panics
///
/// If the glove has no base.
pub(super) fn base_of<W: ActorWorld>(world: &W, glove: ActorIndex) -> ActorIndex {
    let marker = world.actors().get(glove).partner;
    let marker = marker.expect("the boxing glove has a base");
    world.actors().of_marker(world.markers(), marker)
}

/// A frame: the base moves by its timer while its glove rises or sinks, and hums.
#[doc(alias = "func_808001CC_chboxingglove")]
pub fn update<W: BoxingGloveWorld>(world: &mut W, actor: ActorIndex) {
    let drops = match AnimationIndex(world.actors().get(actor).territory.kind_state()) {
        RISE => Some([0.0, DROP]),
        SINK => Some([DROP, 0.0]),
        _ => None,
    };
    if let Some([at_end, at_start]) = drops {
        timer_ran_out(world, actor);
        let home = local::<W, Home>(world, actor).height;
        let this = world.actors_mut().get_mut(actor);
        this.position.y = home - remap_clamped(this.timer, 0.0, MOVE_SECONDS, at_end, at_start);
    }
    let this = world.actors().get(actor);
    if drops.is_some() || this.loop_sound.is_some() {
        let position = this.position;
        let sound = world.content().enemies.boxing_glove.hum;
        world.update_loop_sound(actor, &position, drops.is_some(), sound);
    }
}

/// The first update: the base hides below its home.
#[doc(alias = "func_808002AC_chboxingglove")]
pub fn first_update<W: BoxingGloveWorld>(world: &mut W, actor: ActorIndex) {
    let this = world.actors_mut().get_mut(actor);
    let height = this.position.y;
    this.position.y = height - DROP;
    this.lifecycle.set_visible(false);
    this.timer = FIRST_REST;
    local_mut::<W, Home>(world, actor).height = height;
}
