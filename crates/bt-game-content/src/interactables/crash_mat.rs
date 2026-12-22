//! The crash mat and the jelly castle (TUs `ch/crashmat.c`, `ch/jellycastle.c`, overlays
//! `chcrashmat` and `chjellycastle`, 2 functions each): a sound when the main player lands on the
//! mat, at most every half second.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_80800000_chcrashmat`, `func_80800000_chjellycastle` | [`update`] |
//! | `chcrashmat_entrypoint_0` | [`mat_info`], [`mat_entry`] |
//! | `chjellycastle_entrypoint_0` | [`jelly_castle_info`], [`jelly_castle_entry`] |
//!
//! # Equivalence decisions
//!
//! - **\[D\] One update for both kinds** (N-6): the two originals are the same function; both
//!   aliases sit on [`update`].
//! - **\[D\] The services.** One method per callee that leaves the content ([`CrashMatServices`]).

use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindEntry};
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId};
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::world::ActorWorld;
use bt_game_core::actors::player::PlayerSlot;

/// The crash mat's actor id.
pub const CRASH_MAT: ActorId = ActorId(0x50B);
/// The jelly castle's actor id.
pub const JELLY_CASTLE: ActorId = ActorId(0x50C);
/// The overlays' places in the overlay table and where the descriptors lie in them
/// (`D_808000A0_chcrashmat`, `D_808000A0_chjellycastle`).
const MAT_OVERLAY: u16 = 618;
const JELLY_OVERLAY: u16 = 619;
const DESCRIPTOR: u32 = 0x8080_00A0;

/// The main player's slot: the mat sounds for it only (the original tests the slot for 0).
const MAIN_PLAYER: PlayerSlot = PlayerSlot(0);
/// The sound of the landing (a packed sound word).
const LANDING_SOUND: u32 = 0x599C_5699;
/// Seconds before the mat sounds again.
const COOLDOWN: f32 = 0.5;

/// What the mats ask of the game outside the content, one method per original callee that leaves
/// it (D-W5-41).
pub trait CrashMatServices: ActorWorld {
    /// `_plsu_entrypoint_3`: the player standing firm on a marker, `PlayerSlot::NONE` for none
    /// (`Players::slot_standing_on`).
    fn slot_standing_on(&mut self, marker: MarkerId) -> PlayerSlot;

    /// `func_800D90A4`: steps a timer by the frame's time; a timer that ran out stays at 0
    /// (`FrameTime::step_timer_or_expire`).
    fn step_timer_or_expire(&mut self, timer: &mut f32) -> bool;

    /// `func_800C3F48`: plays a packed sound.
    fn play_packed_sound(&mut self, packed: u32);
}

/// The crash mat's entry for the registry.
pub fn mat_entry<W: CrashMatServices>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(MAT_OVERLAY, DESCRIPTOR),
        info: mat_info::<W>,
    }
}

/// The jelly castle's entry for the registry.
pub fn jelly_castle_entry<W: CrashMatServices>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(JELLY_OVERLAY, DESCRIPTOR),
        info: jelly_castle_info::<W>,
    }
}

/// The kinds of this module with their actor ids.
pub fn crash_mat_kinds<W: CrashMatServices>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![
        (CRASH_MAT, mat_entry::<W>()),
        (JELLY_CASTLE, jelly_castle_entry::<W>()),
    ]
}

/// The crash mat's descriptor: the update of this module.
#[doc(alias = "chcrashmat_entrypoint_0")]
pub fn mat_info<W: CrashMatServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W> as ActorHook<W>),
        ..ActorInfo::default()
    }
}

/// The jelly castle's descriptor: the same update.
#[doc(alias = "chjellycastle_entrypoint_0")]
pub fn jelly_castle_info<W: CrashMatServices>() -> ActorInfo<W> {
    mat_info::<W>()
}

/// A frame: when the main player did not stand on the mat the frame before, the cooldown has run
/// out and the main player stands on it now, the landing sounds and the cooldown starts; the
/// latch remembers whether the main player stands on it.
#[doc(alias = "func_80800000_chcrashmat")]
#[doc(alias = "func_80800000_chjellycastle")]
pub fn update<W: CrashMatServices>(world: &mut W, actor: ActorIndex) {
    let marker = world
        .actors()
        .get(actor)
        .marker
        .expect("a mat has a marker");
    let landed = world.slot_standing_on(marker) == MAIN_PLAYER;
    if landed {
        let mut timer = world.actors().get(actor).timer;
        let ran_out = world.step_timer_or_expire(&mut timer);
        world.actors_mut().get_mut(actor).timer = timer;
        if ran_out && !world.actors().get(actor).lifecycle.kind_latch() {
            world.play_packed_sound(LANDING_SOUND);
            world.actors_mut().get_mut(actor).timer = COOLDOWN;
        }
    }
    world
        .actors_mut()
        .get_mut(actor)
        .lifecycle
        .set_kind_latch(landed);
}
