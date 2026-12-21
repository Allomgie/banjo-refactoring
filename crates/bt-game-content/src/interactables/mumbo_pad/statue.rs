//! The statue of a Mumbo pad (TU `ch/mumbo/padstatue.c`, overlay `chmumbopadstatue`, 3
//! functions): a statue that stands where a pad's spell is cast and explodes when it is shot.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_80800000_chmumbopadstatue` | [`first_update`] |
//! | `func_80800008_chmumbopadstatue` | [`on_message`] |
//! | `chmumbopadstatue_entrypoint_0` | [`info`], [`entry`] |
//!
//! # Equivalence decisions
//!
//! - **\[D\] The first update.** The descriptor's first-update slot holds an empty function; it
//!   is a hook of its own here, empty, so that the framework runs the one-time step as it does.
//! - **\[D\] The services.** One method per original callee outside the overlay
//!   ([`StatueServices`]).

use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindEntry};
use crate::state::ContentWorld;
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::world::{ActorWorld, ParticleScriptRef, SoundScriptRef};
use bt_game_core::subsystems::effects::exploder::kind::ExploderOptions;
use bt_render::particles::manager::EmitterId;

/// The statue's actor id.
pub const PAD_STATUE: ActorId = ActorId(0x202);
/// The overlay `chmumbopadstatue`'s place in the overlay table, and where the descriptor lies in
/// it (`D_80800120_chmumbopadstatue`).
const OVERLAY: u16 = 488;
const DESCRIPTOR: u32 = 0x8080_0120;

/// The explosion's options: the statue is made uncollidable and removed.
const EXPLOSION: ExploderOptions =
    ExploderOptions(ExploderOptions::DETACH_SOURCE.0 | ExploderOptions::REMOVE_SOURCE.0);

/// The statue's ROM content.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PadStatueData {
    /// `D_808000A0_chmumbopadstatue`: the particles of the burst.
    pub burst: ParticleScriptRef,
    /// `D_8080010C_chmumbopadstatue`: the burst's sound.
    pub sound: SoundScriptRef,
}

/// What the statue asks of the game outside the content, one method per original callee that
/// leaves it (D-W5-41).
pub trait StatueServices: ActorWorld + ContentWorld {
    /// `_chexploder_entrypoint_3`: starts an explosion of a source (`exploder::explode`; bound
    /// `ExploderBounds`).
    fn explode(&mut self, source: ActorIndex, position: Option<&Vec3>, options: ExploderOptions);

    /// `func_800BABB8` with an emitter: runs a particle script at a position, with the position
    /// as the point too and a scale (`ExplosionWorld::run_emitter_script`).
    fn run_emitter_script(
        &mut self,
        emitter: EmitterId,
        at: &Vec3,
        scale: f32,
        script: ParticleScriptRef,
    );

    /// `func_800C4AF0`: runs a sound script on a new source at a position
    /// (`SoundWorld::play_sound_script`).
    fn play_sound_script(&mut self, position: Option<&Vec3>, script: Option<SoundScriptRef>);
}

/// The statue's entry for the registry.
pub fn entry<W: StatueServices>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(OVERLAY, DESCRIPTOR),
        info: info::<W>,
    }
}

/// The statue's descriptor: the hooks of this module.
#[doc(alias = "chmumbopadstatue_entrypoint_0")]
pub fn info<W: StatueServices>() -> ActorInfo<W> {
    ActorInfo {
        first_update: Some(first_update::<W> as ActorHook<W>),
        on_message: Some(on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The first update: nothing.
#[doc(alias = "func_80800000_chmumbopadstatue")]
pub fn first_update<W: StatueServices>(_world: &mut W, _actor: ActorIndex) {}

/// The messages: a shot explodes the statue, with the burst and its sound, and answers 1; the
/// others answer 0.
#[doc(alias = "func_80800008_chmumbopadstatue")]
pub fn on_message<W: StatueServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    if message != Message::SHOT {
        return 0;
    }
    let (position, scale) = {
        let this = world.actors().get(actor);
        (this.position, this.scale)
    };
    world.explode(actor, Some(&position), EXPLOSION);
    let data = world.content().interactables.mumbo_pad_statue;
    world.run_emitter_script(EmitterId::default(), &position, scale, data.burst);
    world.play_sound_script(Some(&position), Some(data.sound));
    1
}
