use bt_core::time::FrameTime;

use crate::world::World;

/// `EngineWorld::frame_time`: the accessor of the engine's frame time (a state read, form (e)): no original
/// function, the generated form would read the delta.
pub(in crate::world) fn frame_time(world: &World) -> &FrameTime {
    &world.engine.frame_time
}

/// The frame-count throttle (a state read, form (e)): no original function.
pub(in crate::world) fn frame_throttle_mut(world: &mut World) -> &mut bt_core::time::FrameThrottle {
    &mut world.engine.frame_throttle
}
