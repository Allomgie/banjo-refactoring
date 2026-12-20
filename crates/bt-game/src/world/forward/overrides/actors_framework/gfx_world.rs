use crate::world::World;
use bt_render::gfx::split_screen::ViewHandle;

/// `func_800A8984`. Rule: i32 to usize as C converts (`as`).
pub(in crate::world) fn pane_view(world: &mut World, pane: i32) -> Option<ViewHandle> {
    world.render.screen.split.view(pane as usize)
}

/// `func_800A8948`. Rule: i32 to usize as C converts (`as`).
pub(in crate::world) fn unbind_pane_view(world: &mut World, pane: i32) {
    let _ = world.render.screen.split.unbind_view(pane as usize);
}
