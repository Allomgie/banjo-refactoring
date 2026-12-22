//! The three barriers in front of worlds' entrances that are blown up: Hailfire Peaks' door
//! (`overlays/ch/lava/entrydoor.c`), Glitter Gulch Mine's grille (`ch/mine/entrygrille.c`) and
//! Terrydactyland's teeth (`ch/terryteeth.c`). One module over [`BarrierParams`]: the three
//! differ in their world, their flag, their cutscene, their burst and in which of the two
//! messages sets the flag.
//!
//! | Original | Rust |
//! |---|---|
//! | `chlavaentrydoor_entrypoint_0` | [`hfp_barrier_info`] |
//! | `func_808000CC_chlavaentrydoor` | [`hfp_barrier_first_update`] |
//! | `func_80800000_chlavaentrydoor` | [`hfp_barrier_on_message`] |
//! | `chmineentrygrille_entrypoint_0` | [`ggm_barrier_info`] |
//! | `func_808000C4_chmineentrygrille` | [`ggm_barrier_first_update`] |
//! | `func_80800000_chmineentrygrille` | [`ggm_barrier_on_message`] |
//! | `chterryteeth_entrypoint_0` | [`tdl_barrier_info`] |
//! | `func_80800000_chterryteeth` | [`tdl_barrier_first_update`] |
//! | `func_8080006C_chterryteeth` | [`tdl_barrier_on_message`] |

use super::{
    GateParams, PROGRESS_OPENED_WORLD_GGM, PROGRESS_OPENED_WORLD_HFP, PROGRESS_OPENED_WORLD_TDL,
    WorldEntryServices, mark_for_deletion,
};
use crate::interactables::door;
use crate::kind::ActorInfo;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorHook, MessageHook};
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::subsystems::cheats::Cheat;
use bt_game_core::subsystems::effects::exploder::kind::{DustKind, ExploderOptions};
use bt_game_core::subsystems::progress::world_unlocks::WorldIndex;
use bt_render::particles::manager::EmitterId;

/// The three barriers (the index of their burst in the content's table).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Barrier {
    /// Hailfire Peaks' door.
    HailfirePeaks,
    /// Glitter Gulch Mine's grille.
    GlitterGulchMine,
    /// Terrydactyland's teeth.
    Terrydactyland,
}

/// What a barrier asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BarrierParams {
    /// Which barrier it is.
    pub which: Barrier,
    /// The world, its flag and its cutscene.
    pub gate: GateParams,
    /// Whether the message that blows the barrier up sets the flag (the other message, the
    /// exploder's report, sets it otherwise).
    pub flag_on_open_message: bool,
}

/// Hailfire Peaks' door.
pub const HFP_BARRIER_PARAMS: BarrierParams = BarrierParams {
    which: Barrier::HailfirePeaks,
    gate: GateParams {
        world: WorldIndex(6),
        opened: PROGRESS_OPENED_WORLD_HFP,
        opening_cutscene: 0x80,
    },
    flag_on_open_message: false,
};
/// Glitter Gulch Mine's grille.
pub const GGM_BARRIER_PARAMS: BarrierParams = BarrierParams {
    which: Barrier::GlitterGulchMine,
    gate: GateParams {
        world: WorldIndex(1),
        opened: PROGRESS_OPENED_WORLD_GGM,
        opening_cutscene: 0x7B,
    },
    flag_on_open_message: true,
};
/// Terrydactyland's teeth.
pub const TDL_BARRIER_PARAMS: BarrierParams = BarrierParams {
    which: Barrier::Terrydactyland,
    gate: GateParams {
        world: WorldIndex(4),
        opened: PROGRESS_OPENED_WORLD_TDL,
        opening_cutscene: 0x7E,
    },
    flag_on_open_message: false,
};

/// The options the explosion starts with.
const EXPLOSION: ExploderOptions = ExploderOptions(8);
/// The impact sound of the pieces and the dust of their impact (a kind and a scale).
const IMPACT_SOUND: i32 = 6;
const DUST: DustKind = DustKind(2);
const DUST_SCALE: f32 = 1.0;

/// Hailfire Peaks' door's descriptor with the kind's hooks (the overlay's getter).
#[doc(alias = "chlavaentrydoor_entrypoint_0")]
pub fn hfp_barrier_info<W: WorldEntryServices>() -> ActorInfo<W> {
    ActorInfo {
        first_update: Some(hfp_barrier_first_update::<W> as ActorHook<W>),
        on_message: Some(hfp_barrier_on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// Glitter Gulch Mine's grille's descriptor with the kind's hooks (the overlay's getter).
#[doc(alias = "chmineentrygrille_entrypoint_0")]
pub fn ggm_barrier_info<W: WorldEntryServices>() -> ActorInfo<W> {
    ActorInfo {
        first_update: Some(ggm_barrier_first_update::<W> as ActorHook<W>),
        on_message: Some(ggm_barrier_on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// Terrydactyland's teeth's descriptor with the kind's hooks (the overlay's getter).
#[doc(alias = "chterryteeth_entrypoint_0")]
pub fn tdl_barrier_info<W: WorldEntryServices>() -> ActorInfo<W> {
    ActorInfo {
        first_update: Some(tdl_barrier_first_update::<W> as ActorHook<W>),
        on_message: Some(tdl_barrier_on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The first update of a barrier: if its world may open, the flag is set and the barrier goes
/// away; else the cheat takes it away unless the world's opening cutscene runs.
pub fn barrier_first_update<W: WorldEntryServices>(
    world: &mut W,
    actor: ActorIndex,
    barrier: &BarrierParams,
) {
    let gate = &barrier.gate;
    if world.entrance_may_open(gate.world) {
        world.set_progress_flag(gate.opened);
        mark_for_deletion(world, actor);
        return;
    }
    if world.cheat_active(Cheat::OPEN_ALL_WORLDS) && !world.cutscene_runs(gate.opening_cutscene) {
        mark_for_deletion(world, actor);
    }
}

/// The messages of a barrier: told to open it explodes; told that it exploded it tunes the
/// pieces, bursts into debris with a crash and (for the barriers whose flag is set by this
/// message) sets its flag. The reply is 1 for these two, 0 for any other message.
pub fn barrier_on_message<W: WorldEntryServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    barrier: &BarrierParams,
) -> i32 {
    match message {
        door::messages::OPEN => {
            let position = world.actors().get(actor).position;
            world.explode(actor, Some(&position), EXPLOSION);
            if barrier.flag_on_open_message {
                world.set_progress_flag(barrier.gate.opened);
            }
            1
        }
        Message::EXPLODED => {
            let exploder = world.exploder_of_message();
            world.set_exploder_impact_sound(exploder, IMPACT_SOUND);
            world.set_exploder_dust(exploder, DUST, DUST_SCALE);
            let burst =
                world.content().interactables.world_entry_doors.barriers[barrier.which as usize];
            let (position, scale) = {
                let this = world.actors().get(actor);
                (this.position, this.scale)
            };
            world.run_particle_script(
                EmitterId(0),
                Some(&position),
                Some(&position),
                scale,
                burst.debris,
            );
            world.play_sound_script(Some(&position), Some(burst.crash));
            if !barrier.flag_on_open_message {
                world.set_progress_flag(barrier.gate.opened);
            }
            1
        }
        _ => 0,
    }
}

/// Hailfire Peaks' door's first update.
#[doc(alias = "func_808000CC_chlavaentrydoor")]
pub fn hfp_barrier_first_update<W: WorldEntryServices>(world: &mut W, actor: ActorIndex) {
    barrier_first_update(world, actor, &HFP_BARRIER_PARAMS);
}

/// Hailfire Peaks' door's message hook.
#[doc(alias = "func_80800000_chlavaentrydoor")]
pub fn hfp_barrier_on_message<W: WorldEntryServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    barrier_on_message(world, actor, message, &HFP_BARRIER_PARAMS)
}

/// Glitter Gulch Mine's grille's first update.
#[doc(alias = "func_808000C4_chmineentrygrille")]
pub fn ggm_barrier_first_update<W: WorldEntryServices>(world: &mut W, actor: ActorIndex) {
    barrier_first_update(world, actor, &GGM_BARRIER_PARAMS);
}

/// Glitter Gulch Mine's grille's message hook.
#[doc(alias = "func_80800000_chmineentrygrille")]
pub fn ggm_barrier_on_message<W: WorldEntryServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    barrier_on_message(world, actor, message, &GGM_BARRIER_PARAMS)
}

/// Terrydactyland's teeth's first update.
#[doc(alias = "func_80800000_chterryteeth")]
pub fn tdl_barrier_first_update<W: WorldEntryServices>(world: &mut W, actor: ActorIndex) {
    barrier_first_update(world, actor, &TDL_BARRIER_PARAMS);
}

/// Terrydactyland's teeth's message hook.
#[doc(alias = "func_8080006C_chterryteeth")]
pub fn tdl_barrier_on_message<W: WorldEntryServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    barrier_on_message(world, actor, message, &TDL_BARRIER_PARAMS)
}
