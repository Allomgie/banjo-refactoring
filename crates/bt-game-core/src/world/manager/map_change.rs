//! The map change: loading a map, unloading it and carrying out the warp
//! request (`func_800A72A4`, `func_800A7380`, `func_800A76F4`, `func_800A718C`;
//! `core2/1E80A70.c`).
//!
//! The four functions are lists of up-calls in the original's order (4b §5.3
//! step 9; `g1/manager.md` F17 to F20): they keep no state of their own and
//! reach every other module through its service trait ([`MapChange`] names
//! them). What they take from the world's own state is the level
//! ([`WorldManager::level`](super::WorldManager::level)), the game's block
//! ([`GameCore`]) with the warp request, and the world's block.
//!
//! # Equivalence decisions
//!
//! - **The defragmentation is not ported** (D-20, R-3.6): `func_801101C0` (the
//!   camera's component sizes), `func_80081724` (the overlay tidy, called three
//!   times) and the loop of `func_800A71E0`, whose first call
//!   (`func_800D58CC`) is the only step with an effect left: it is the second
//!   [`release_deferred_assets`](crate::actors::framework::world::ModelWorld::release_deferred_assets)
//!   of an [`unload_map`] with `flush`.
//! - **The kind of an up-call whose original is a K&R declaration:**
//!   `_gcsectionDll_entrypoint_4` is called without an argument in
//!   `func_800A72A4`; the map stays in its argument register, so the port asks
//!   [`ManagerWorld::map_level`] for the map (\[D\]).
//! - **A bug of the original (category G, `DEVIATIONS` §1):** `func_800A76F4`
//!   reads the request's map after it has cleared it, so the level it compares
//!   with the current one is the level of map 0 ([`MapId::NONE`]), not the
//!   level of the map that is about to load. The port reproduces it and asks
//!   [`ManagerWorld::map_level`] for [`MapId::NONE`].
//! - **Maps and entrances of the request are halfwords and bytes** (the
//!   original stores them so); `func_800A76F4` passes them to `load_map` as
//!   `int`s. The map is sign-extended in the original and zero-extended here:
//!   the maps of the game are far below 0x8000.

use super::{GameCore, ManagerState, ManagerWorld, MapId, WarpRequest, free_world, init_world};
use crate::actors::framework::world::{
    EngineWorld, FrameworkWorld, ModelRenderWorld, ModelWorld, MusicWorld, PlatformWorld,
    SoundWorld,
};
use crate::session::SessionWorld;
use crate::subsystems::camera::{CameraWorld, ViewWorld};
use crate::subsystems::cutscene::CutsceneWorld;
use crate::subsystems::progress::{GameFlag, ProgressWorld};
use crate::world::scene::SceneWorld;

/// What the map change reaches.
pub trait MapChange:
    ManagerState
    + ManagerWorld
    + FrameworkWorld
    + SessionWorld
    + CameraWorld
    + MusicWorld
    + ModelRenderWorld
    + SceneWorld
    + ViewWorld
    + SoundWorld
    + PlatformWorld
    + ModelWorld
    + EngineWorld
    + CutsceneWorld
    + ProgressWorld
{
}

impl<W> MapChange for W where
    W: ManagerState
        + ManagerWorld
        + FrameworkWorld
        + SessionWorld
        + CameraWorld
        + MusicWorld
        + ModelRenderWorld
        + SceneWorld
        + ViewWorld
        + SoundWorld
        + PlatformWorld
        + ModelWorld
        + EngineWorld
        + CutsceneWorld
        + ProgressWorld
{
}

/// F17 \[fixed\]. Puts the view at the default place of a fresh map: the origin,
/// turned and moved back along its axis, then rebuilt.
#[doc(alias = "func_800A718C")]
pub fn reset_default_view<W: ViewWorld>(world: &mut W) {
    world.set_camera_position(0.0, 0.0, 0.0);
    world.set_camera_rotation(-30.0, 30.0, 0.0);
    world.advance_camera(6000.0);
    world.rebuild_camera();
}

/// F18 \[fixed\]. Loads a map: the level is left and entered again when it
/// changes or when asked (`reload_level`, `reset_game`; with `reset_game` the
/// game's subsystems are shut down and set up between the two); then the map's
/// buffers, the views, the world's set-up and the default view.
#[doc(alias = "func_800A72A4")]
pub fn load_map<W: MapChange>(
    world: &mut W,
    map: MapId,
    entrance: i32,
    reload_level: bool,
    reset_game: bool,
) {
    let old_level = world.manager().level;
    let new_level = world.map_level(map);
    world.reset_world_objects();
    world.release_map(true);
    if reset_game || reload_level || new_level != old_level {
        world.leave_level();
        if reset_game {
            world.free_game();
            world.init_game(true);
        }
        world.enter_level(map, entrance);
    }
    world.prepare_map(map);
    world.init_views(map, entrance);
    init_world(world, map, entrance, 0);
    reset_default_view(world);
}

/// F19 \[fixed\]. Unloads the current map; with `flush` the deferred assets are
/// released a second time (what is left of the original's tidy loop).
#[doc(alias = "func_800A7380")]
pub fn unload_map<W: MapChange>(world: &mut W, flush: bool) {
    free_world(world);
    world.free_views();
    world.free_finished_sources();
    world.update_music();
    world.wait_for_graphics();
    world.evict_assets();
    world.release_deferred_assets();
    world.release_pose_buffers();
    if flush {
        world.release_deferred_assets();
    }
}

/// F20 \[fixed\]. Carries out the warp request: takes it out of the game's
/// block, goes to the loading mode, stores the old map's state unless a flag
/// forbids it, unloads, loads, and goes to `mode`.
///
/// The game's own `carried_over` halfword is saved before and restored after
/// the change, and `mode_after_load` holds the low byte of `mode` while the
/// change runs (2 afterwards).
#[doc(alias = "func_800A76F4")]
pub fn change_map<W: MapChange>(world: &mut W, mode: i16) {
    world.update_music();
    let requested_map = world.manager().game.warp.map;
    world.start_intro_sync(requested_map);
    world.wait_for_graphics();
    let carried_over = world.manager().game.carried_over;
    let warp = take_warp(&mut world.manager_mut().game);
    world.set_game_mode(GameCore::MODE_LOADING, 0);
    store_mode_after_load(&mut world.manager_mut().game, mode);
    world.set_spawn_after_load(0);
    if should_store_map_state(world) {
        let map = world.manager().current_map();
        world.store_map_state(map);
    }
    unload_map(world, true);
    load_map(
        world,
        warp.map,
        i32::from(warp.entrance),
        warp.reload_level != 0,
        warp.reset_game != 0,
    );
    world.set_spawn_after_load(1);
    world.spawn_after_load();
    world.wait_for_intro_sync();
    let game = &mut world.manager_mut().game;
    game.carried_over = carried_over;
    game.mode_after_load = 2;
    world.set_game_mode(mode, i32::from(warp.transition));
    world.note_map_loaded();
}

/// H6 \[preferred\]. Stores the mode the game goes to after the change, as the
/// low byte (`func_800A8190` hands the byte out), for the change to run with.
/// Nothing the oracle can see reads it before `change_map` sets it back to 2,
/// so its unit test checks the byte.
fn store_mode_after_load(game: &mut GameCore, mode: i16) {
    game.mode_after_load = mode as u8;
}

/// H3 \[preferred\]. The warp request as `change_map` takes it out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct TakenWarp {
    map: MapId,
    entrance: u8,
    transition: u8,
    reload_level: u8,
    reset_game: u8,
}

/// H4 \[preferred\]. Copies the five bytes of the request out and clears them
/// (the kind, `transition_entry` and `reload_level_next` stay).
fn take_warp(game: &mut GameCore) -> TakenWarp {
    let warp = &mut game.warp;
    let taken = TakenWarp {
        map: warp.map,
        entrance: warp.entrance,
        transition: warp.transition,
        reload_level: warp.reload_level,
        reset_game: warp.reset_game,
    };
    *warp = WarpRequest {
        map: MapId::NONE,
        entrance: 0,
        transition: 0,
        reload_level: 0,
        reset_game: 0,
        ..*warp
    };
    taken
}

/// H5 \[preferred\]. Whether the old map's state is stored: the one-shot flag
/// is replaced by `false` first, the level of the (already cleared) request
/// map is asked only if the flag was set, the second flag only if the first
/// test let the store pass.
fn should_store_map_state<W: MapChange>(world: &mut W) -> bool {
    if world.replace_progress_flag(GameFlag::SKIP_MAP_STATE_STORE_ONCE, false) {
        let level = world.manager().level;
        if world.map_level(MapId::NONE) != level {
            return false;
        }
    }
    !world.progress_flag(GameFlag::MAP_STATE_STORE_OFF)
}

#[cfg(test)]
mod tests {
    use super::super::WorldState;
    use super::*;

    #[test]
    fn taking_the_warp_clears_five_bytes_and_keeps_the_rest() {
        let mut game = GameCore {
            warp: WarpRequest {
                map: MapId(0x1F),
                kind: super::super::WarpKind::PLAY,
                entrance: 7,
                transition: 3,
                reload_level: 1,
                reset_game: 1,
                transition_entry: 9,
                reload_level_next: 1,
            },
            ..GameCore::default()
        };
        let taken = take_warp(&mut game);
        assert_eq!(
            taken,
            TakenWarp {
                map: MapId(0x1F),
                entrance: 7,
                transition: 3,
                reload_level: 1,
                reset_game: 1,
            }
        );
        assert_eq!(
            game.warp,
            WarpRequest {
                kind: super::super::WarpKind::PLAY,
                transition_entry: 9,
                reload_level_next: 1,
                ..WarpRequest::default()
            }
        );
    }

    #[test]
    fn the_mode_after_load_is_the_low_byte_of_the_mode() {
        let mut game = GameCore::default();
        for (mode, byte) in [
            (3, 3),
            (5, 5),
            (0, 0),
            (255, 255),
            (256, 0),
            (0x1FF, 0xFF),
            (-1, 0xFF),
            (i16::MIN, 0),
        ] {
            store_mode_after_load(&mut game, mode);
            assert_eq!(game.mode_after_load, byte, "mode {mode}");
        }
        assert_eq!(game.carried_over, 0);
    }

    #[test]
    fn the_loading_state_is_the_one_the_session_asks_for() {
        assert_eq!(GameCore::MODE_LOADING, 2);
        assert_eq!(WorldState::LOADING, WorldState(3));
    }
}
