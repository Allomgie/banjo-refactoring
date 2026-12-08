//! The fire sound limiter (`ch/fire/fx.c`, overlay `chfirefx`, actor 0x289; plan `4d/l5/fire.md` C8, C11 to C13):
//! the fires of a frame register with it, and only the `max_audible` nearest play their loop sound.

use super::fire::update_fire_sound;
use super::{FireBounds, LIMITER_FULL, LIMITER_LINKS, marker_of};
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::kind::{ActorId, ActorInfo};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec3;

/// The sound limiter's actor id (the fires look for it).
pub const LIMITER_ID: ActorId = ActorId(0x289);

/// F2. The limiter's descriptor (`chfirefx_entrypoint_1`, `D_80801248_chfirefx`): its id and its hooks. The rest of
/// the descriptor is initialised data of the build.
#[doc(alias = "chfirefx_entrypoint_1")]
pub fn fire_sound_limiter_entry<W: FireBounds>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: LIMITER_ID,
        update: Some(limiter_update::<W>),
        first_update: Some(limiter_first_update::<W>),
        ..ActorInfo::default()
    }
}

/// F13. The limiter's first update (`func_80800F00_chfirefx`): no link, no fire, and the number of fires that may
/// play is the actor's yaw.
#[doc(alias = "func_80800F00_chfirefx")]
pub fn limiter_first_update<W: FireBounds>(world: &mut W, actor: ActorIndex) {
    let max_audible = truncate_to_i32(world.actors().get(actor).rotation.y);
    let state = world.limiter_state(actor);
    for link in &mut state.links {
        link.clear();
    }
    state.count = 0;
    state.max_audible = max_audible;
}

/// F14. A frame of the limiter (`func_80800F7C_chfirefx`): the fires that registered are looked up, the update bit
/// is cleared and the count reset; with no more fires than may play, all of them handle their sound, else only
/// the nearest to the main player do.
#[doc(alias = "func_80800F7C_chfirefx")]
pub fn limiter_update<W: FireBounds>(world: &mut W, actor: ActorIndex) {
    let (count, max_audible) = {
        let state = world.limiter_state(actor);
        (state.count, state.max_audible)
    };
    let mut fires = Vec::with_capacity(LIMITER_LINKS);
    for index in 0..usize::try_from(count).unwrap_or(0) {
        let mut link = world.limiter_state(actor).links[index];
        let found = link.actor(world.framework());
        world.limiter_state(actor).links[index] = link;
        if let Some(fire) = found {
            fires.push(fire);
        }
    }
    world.set_update_bit(actor, false);
    world.limiter_state(actor).count = 0;
    if fires.is_empty() {
        return;
    }
    if usize::try_from(max_audible).is_ok_and(|may_play| may_play >= fires.len()) {
        for fire in fires {
            update_fire_sound(world, fire);
        }
        return;
    }
    let listener = world.main_player_position();
    let mut distances: Vec<f32> = fires
        .iter()
        .map(|&fire| vec3::distance_squared(&listener, &world.actors().get(fire).position))
        .collect();
    nearest_first(&mut fires, &mut distances);
    for &fire in fires.iter().take(usize::try_from(max_audible).unwrap_or(0)) {
        update_fire_sound(world, fire);
    }
}

/// F15. Registers a fire with the limiter for this frame (`func_8080116C_chfirefx`): its marker takes the next
/// link and the limiter's update bit is set.
///
/// # Panics
///
/// With [`LIMITER_FULL`] for the seventeenth fire of a frame (the original writes past the links into its own
/// count; a glitch candidate).
#[doc(alias = "func_8080116C_chfirefx")]
pub fn register_with_limiter<W: FireBounds>(world: &mut W, limiter: ActorIndex, fire: ActorIndex) {
    let marker = marker_of(world, fire);
    let state = world.limiter_state(limiter);
    let slot = usize::try_from(state.count).unwrap_or(LIMITER_LINKS);
    assert!(slot < LIMITER_LINKS, "{LIMITER_FULL}");
    state.count += 1;
    let mut link = state.links[slot];
    link.track(world.framework(), Some(marker));
    world.limiter_state(limiter).links[slot] = link;
    world.set_update_bit(limiter, true);
}

/// The insertion sort of the limiter's update: adjacent swaps while a distance is strictly smaller than its
/// predecessor's, so equal distances keep their order and a NaN stays where it is.
pub fn nearest_first(fires: &mut [ActorIndex], distances: &mut [f32]) {
    for start in 1..fires.len() {
        let mut index = start;
        while index > 0 && distances[index] < distances[index - 1] {
            distances.swap(index, index - 1);
            fires.swap(index, index - 1);
            index -= 1;
        }
    }
}
