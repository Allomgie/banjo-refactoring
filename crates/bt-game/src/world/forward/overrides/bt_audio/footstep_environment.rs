use crate::world::World;
use bt_audio::sfx::footsteps::*;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::world::spatial::SurfaceFlags;

/// `func_80101E14`. Rule: ActorRef unwraps to usize; ActorIndex wraps usize.
pub(in crate::world) fn animation_at_frame(world: &mut World, actor: ActorRef, frame: f32) -> bool {
    bt_game_core::actors::framework::animation::playback::has_passed(
        world,
        ActorIndex(actor.0),
        frame,
    )
}

/// `func_800C84B0`. Rule: i32 to u32 as C converts (`as`); SurfaceFlags wraps u32; SurfaceKind unwraps to i32.
pub(in crate::world) fn surface_of_flags(world: &mut World, flags: i32) -> i32 {
    bt_game_core::subsystems::collision::queries::surface_kind(world, SurfaceFlags(flags as u32)).0
}
