//! `subsystems::effects::ambient_sounder` (TU `overlays/ch/sounder.c`, overlay `chsounder`; plan
//! `4d/l5/ambient_kinds.md`, F1 to F4): the ambient sounder, a placed actor (actor 0x175) that plays one of
//! two loop sounds by its instance number.
//!
//! | Original | Item |
//! |---|---|
//! | `chsounder_entrypoint_0`, `D_808000BC_chsounder` | [`ambient_sounder_entry`] |
//! | `func_80800000_chsounder` | [`play_ambient_loop`] |
//! | `func_80800078_chsounder` | [`ambient_sounder_on_remove`] |
//! | `func_80800080_chsounder` | [`ambient_sounder_first_update`] |
//!
//! - **\[D\]** The descriptor's data (the model, the flags, the generic hooks `func_80105834`,
//!   `func_8010A730` and `func_80107C2C`) is initialised data of the build; [`ambient_sounder_entry`] sets
//!   the actor id, the update, the removal and the first update.
//! - **\[D\]** The hooks are `pub` so that the oracle's adapters reach them.

use super::ambient_kit::{AmbientBounds, AmbientCue};
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::kind::{ActorId, ActorInfo};

/// The ambient sounder's actor id.
pub const AMBIENT_SOUNDER: ActorId = ActorId(0x175);
/// The instance number of the sounder with the first loop sound.
const INSTANCE_LOW: u32 = 0x32;
/// The instance number of the sounder with the second loop sound.
const INSTANCE_HIGH: u32 = 0x33;
/// The loop sound's range: the default.
const DEFAULT_RANGE: i32 = -1;

/// F1. The ambient sounder's descriptor.
#[doc(alias = "chsounder_entrypoint_0")]
pub fn ambient_sounder_entry<W: AmbientBounds>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: AMBIENT_SOUNDER,
        update: Some(play_ambient_loop::<W>),
        on_remove: Some(ambient_sounder_on_remove::<W>),
        first_update: Some(ambient_sounder_first_update::<W>),
        ..ActorInfo::default()
    }
}

/// F2. The update: the instance number 0x32 or 0x33 keeps its loop sound going at the actor's
/// position (the kit's loop sound, enabled, the default range, the ROM row of each); any other
/// number does nothing.
#[doc(alias = "func_80800000_chsounder")]
pub fn play_ambient_loop<W: AmbientBounds>(world: &mut W, actor: ActorIndex) {
    let this = world.actors().get(actor);
    let (instance, position) = (this.behaviour.instance_number(), this.position);
    let sound = match instance {
        INSTANCE_LOW => AmbientCue::SounderLow,
        INSTANCE_HIGH => AmbientCue::SounderHigh,
        _ => return,
    };
    world.update_loop_sound_in_range(actor, &position, true, DEFAULT_RANGE, sound);
}

/// F3. The removal: nothing.
#[doc(alias = "func_80800078_chsounder")]
pub fn ambient_sounder_on_remove<W: AmbientBounds>(_world: &mut W, _actor: ActorIndex) {}

/// F4. The first update: nothing.
#[doc(alias = "func_80800080_chsounder")]
pub fn ambient_sounder_first_update<W: AmbientBounds>(_world: &mut W, _actor: ActorIndex) {}
