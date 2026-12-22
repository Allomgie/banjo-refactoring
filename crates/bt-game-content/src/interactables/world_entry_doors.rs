//! The entrances of the worlds on the Isle o' Hags (`overlays/ch/lagoon/entrygate.c`,
//! `ch/mayaentrydoor.c`, `ch/witchy/entrygates.c`, `ch/factory/entrydoors.c`,
//! `ch/lava/entrydoor.c`, `ch/mine/entrygrille.c`, `ch/terryteeth.c`, `ch/worlddoors.c`): what
//! stands in front of a world and the sequence that opens it.
//!
//! - the gates and doors of the door library: Jolly Roger's Lagoon's gate and Mayahem Temple's
//!   door here, Witchyworld's two gates in [`witchyworld`] and Grunty Industries' two doors and
//!   their lock in [`grunty_industries`];
//! - the three barriers that are blown up (Hailfire Peaks, Glitter Gulch Mine, Terrydactyland)
//!   in [`barrier`], one module over [`barrier::BarrierParams`];
//! - the controller of the opening sequence (a giant jiggy flies to the entrance and the
//!   entrance is told to open) in [`opening`].
//!
//! The two energy barriers of Cauldron Keep are the module
//! [`cauldron_energy_bars`](super::cauldron_energy_bars).
//!
//! | Original | Rust |
//! |---|---|
//! | `chlagoonentrygate_entrypoint_0` | [`jrl_gate_info`] |
//! | `func_80800000_chlagoonentrygate` | [`jrl_gate_first_update`] |
//! | `func_8080008C_chlagoonentrygate`, `func_808000B8_chwitchyentrygates` | [`creaking_gate_update`] |
//! | `chmayaentrydoor_entrypoint_0` | [`mt_door_info`] |
//! | `func_80800000_chmayaentrydoor` | [`mt_door_first_update`] |
//!
//! - **\[D\] The services are one narrow trait.** [`WorldEntryServices`] has one method per callee
//!   of the group's kinds whose port item is bound by more than the door library's bundle
//!   (`DoorWorld`); the oracle replaces each by the stub of its original. The door library, the
//!   kit's loop sounds, the frame's timers, the camera's shakes and the rumble are called
//!   directly.
//! - **\[D\] The kinds set only their own hooks;** the descriptors' other slots hold the
//!   framework's functions (`func_80105834`, `func_80101870`, `func_80107C2C`, `func_80108ED0`).
//! - **\[A\] The gates' creak.** The creak's timer is the actor's local word 7 and its "has begun"
//!   marker is lifecycle bit 20; the port keeps the timer in [`GateCreak`] and wraps the bit in
//!   `creak_started`.

pub mod barrier;
pub mod grunty_industries;
pub mod opening;
pub mod witchyworld;

use crate::interactables::door::{self, DoorOptions, DoorWorld};
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindEntry, KindState, local, local_mut};
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::animation::playback::start_animation;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::world::{
    ActorWorld, ManagerWorld, ParticleScriptRef, SoundScriptRef,
};
use bt_game_core::subsystems::cheats::Cheat;
use bt_game_core::subsystems::effects::exploder::kind::{DustKind, ExploderOptions};
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::subsystems::progress::world_unlocks::WorldIndex;
use bt_render::gfx::display_list::DisplayList;
use bt_render::particles::manager::EmitterId;

/// The flags that say a world's entrance is open (`gameflags.h`, `PROGRESS_OPENED_WORLD_*`).
pub const PROGRESS_OPENED_WORLD_MT: GameFlag = GameFlag(0x392);
/// See [`PROGRESS_OPENED_WORLD_MT`]: Glitter Gulch Mine.
pub const PROGRESS_OPENED_WORLD_GGM: GameFlag = GameFlag(0x393);
/// See [`PROGRESS_OPENED_WORLD_MT`]: Witchyworld.
pub const PROGRESS_OPENED_WORLD_WW: GameFlag = GameFlag(0x394);
/// See [`PROGRESS_OPENED_WORLD_MT`]: Jolly Roger's Lagoon.
pub const PROGRESS_OPENED_WORLD_JRL: GameFlag = GameFlag(0x395);
/// See [`PROGRESS_OPENED_WORLD_MT`]: Terrydactyland.
pub const PROGRESS_OPENED_WORLD_TDL: GameFlag = GameFlag(0x396);
/// See [`PROGRESS_OPENED_WORLD_MT`]: Grunty Industries.
pub const PROGRESS_OPENED_WORLD_GI: GameFlag = GameFlag(0x397);
/// See [`PROGRESS_OPENED_WORLD_MT`]: Hailfire Peaks.
pub const PROGRESS_OPENED_WORLD_HFP: GameFlag = GameFlag(0x398);
/// See [`PROGRESS_OPENED_WORLD_MT`]: Cauldron Keep.
pub const PROGRESS_OPENED_WORLD_CK: GameFlag = GameFlag(0x39A);
/// See [`PROGRESS_OPENED_WORLD_MT`]: the battle with Hag 1.
pub const PROGRESS_OPENED_WORLD_HAG_1_BATTLE: GameFlag = GameFlag(0x39B);

/// The actor id of the kinds of the group (`D_..._ch*` descriptors, word 0).
pub const JRL_GATE: ActorId = ActorId(0x392);
/// See [`JRL_GATE`]: Mayahem Temple's door.
pub const MT_DOOR: ActorId = ActorId(0x391);
/// See [`JRL_GATE`]: Witchyworld's gates.
pub const WW_GATES: ActorId = ActorId(0x489);
/// See [`JRL_GATE`]: Grunty Industries' doors.
pub const GI_DOORS: ActorId = ActorId(0x48B);
/// See [`JRL_GATE`]: Grunty Industries' lock.
pub const GI_LOCK: ActorId = ActorId(0x4DB);
/// See [`JRL_GATE`]: Hailfire Peaks' barrier.
pub const HFP_BARRIER: ActorId = ActorId(0x394);
/// See [`JRL_GATE`]: Glitter Gulch Mine's barrier.
pub const GGM_BARRIER: ActorId = ActorId(0x393);
/// See [`JRL_GATE`]: Terrydactyland's barrier.
pub const TDL_BARRIER: ActorId = ActorId(0x396);
/// See [`JRL_GATE`]: the opening sequence's controller.
pub const WORLD_OPENING: ActorId = ActorId(0x51B);

/// What the entrances' functions reach of the game: the door library's bundle, what the standard
/// hooks of their descriptors reach, and one method per callee that leaves the content (the
/// bound of the port item is named in each).
pub trait WorldEntryServices: DoorWorld + ManagerWorld {
    /// Whether a world's entrance may open now (`_sujiggy_entrypoint_20`;
    /// `world_unlocks::entrance_may_open`, `WorldUnlockServices`).
    fn entrance_may_open(&mut self, world: WorldIndex) -> bool;

    /// The variant of the prop at a world's entrance (`_sujiggy_entrypoint_22`; the field
    /// `WorldRow::door_style` of `WorldUnlockServices::world_table`).
    fn door_style(&mut self, world: WorldIndex) -> u8;

    /// The actor id of a world's entrance door (`_sujiggy_entrypoint_23`; the field
    /// `WorldRow::door_target` of `WorldUnlockServices::world_table`).
    fn door_target(&mut self, world: WorldIndex) -> u16;

    /// Whether a cheat is on (`func_800D3E40`; `cheats::cheat_active`,
    /// `ProgressWorld + CheatTablesQuery`).
    fn cheat_active(&mut self, cheat: Cheat) -> bool;

    /// Gives an actor a model and an animation asset; the model it had (`func_80103140`;
    /// `model::set_model`, `ResourceWorld`: the asset cache is not the oracle's).
    fn set_model(&mut self, actor: ActorIndex, model: u16, animation: u16) -> u16;

    /// Runs a particle script (`func_800BABB8`; `ParticleWorld::run_particle_script`).
    fn run_particle_script(
        &mut self,
        emitter: EmitterId,
        position: Option<&Vec3>,
        point: Option<&Vec3>,
        scale: f32,
        script: ParticleScriptRef,
    ) -> EmitterId;

    /// Runs a particle script at a position with a count (`func_800BBCB8`;
    /// `ParticleWorld::create_from_script`).
    fn create_from_script(
        &mut self,
        position: &Vec3,
        point: Option<&Vec3>,
        scale: f32,
        count: i32,
        script: ParticleScriptRef,
    ) -> EmitterId;

    /// Starts an explosion of `source` (`_chexploder_entrypoint_3`; `exploder::explode`,
    /// `ExploderBounds`).
    fn explode(&mut self, source: ActorIndex, position: Option<&Vec3>, options: ExploderOptions);

    /// The exploder that sent the message in flight: `func_80106790(func_80101080())`
    /// (`ActorArray::of_marker` of the reply register's marker; `ActorWorld` with the reply
    /// register, kept a service as `BreakServices` has it).
    fn exploder_of_message(&mut self) -> ActorIndex;

    /// Sets the impact sound of the pieces (`_chexploder_entrypoint_13`;
    /// `exploder::set_exploder_impact_sound`, `ExploderBounds`).
    fn set_exploder_impact_sound(&mut self, exploder: ActorIndex, sound: i32);

    /// Sets the dust of an impact and its scale (`_chexploder_entrypoint_15`;
    /// `exploder::set_exploder_dust`, `ExploderBounds`).
    fn set_exploder_dust(&mut self, exploder: ActorIndex, kind: DustKind, scale: f32);

    /// Zaps the actor with an electric spark at a position (`_chelectricfence_entrypoint_1`;
    /// `electric_sparks::electric_zap`, `ElectricSparkBounds`).
    fn electric_zap(&mut self, actor: ActorIndex, position: &Vec3);

    /// The sphere around a marker (`func_800EC75C`; `markers::bounds`, `ActorWorld + ModelWorld`).
    fn marker_bounds(&mut self, marker: MarkerId) -> (f32, Vec3);

    /// The progress of the main camera's node camera; 0 without a camera
    /// (`_capod_entrypoint_18`; `pod::main_node_camera_progress`, `PodWorld`).
    fn main_node_camera_progress(&mut self) -> f32;

    /// The radius of the actor's model times its scale (`func_80103EAC`;
    /// `metrics::scaled_model_radius`, `ActorWorld + ModelWorld`).
    fn scaled_model_radius(&mut self, actor: ActorIndex) -> f32;

    /// The asset of an id in the cache, as the draw takes it (`func_800D674C`).
    fn model_asset(&mut self, id: u16) -> u32;

    /// Draws a model at a position with a rotation, a scale and an extra transform, from an
    /// asset (`func_800DE498`; `bt_render` `ModelDrawer::draw`).
    fn draw_model_at(
        &mut self,
        list: &mut DisplayList,
        position: &Vec3,
        rotation: &Vec3,
        scale: f32,
        extra: i32,
        asset: u32,
    );

    /// The standard draw of an actor (`func_80101870`; `model_draw::set_standard_draw`,
    /// `DrawWorld + ManagerWorld`).
    fn standard_draw(&mut self, actor: ActorIndex, list: &mut DisplayList);

    /// Tints the area the RDP draws into (`func_800B99CC`; `tint::tint_active_scissor`,
    /// `bt_render`).
    fn tint_active_scissor(&mut self, list: &mut DisplayList, alpha: i32, colour: [i32; 3]);
}

/// The burst a barrier or the lock makes when it breaks: a particle script and a sound script
/// (ROM content).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BurstScripts {
    /// The particle script.
    pub debris: ParticleScriptRef,
    /// The sound script.
    pub crash: SoundScriptRef,
}

/// The ROM content of the entrances: the barriers' bursts (Hailfire Peaks, Glitter Gulch Mine,
/// Terrydactyland, by [`barrier::Barrier`]), the lock's burst and the opening sequence's tables.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WorldEntryDoorsData {
    /// `D_80800150_chlavaentrydoor` with `D_80800190_chlavaentrydoor`, `D_80800140_chmineentrygrille`
    /// with `D_80800180_chmineentrygrille` and `D_80800150_chterryteeth` with
    /// `D_80800190_chterryteeth`.
    pub barriers: [BurstScripts; 3],
    /// `D_808002F8_chfactoryentrydoors` with `D_80800390_chfactoryentrydoors`.
    pub lock: BurstScripts,
    /// The opening sequence's tables.
    pub opening: opening::OpeningData,
}

/// What a gate asks for: its world, the flag that says it is open and the cutscene that stops
/// the cheat from opening it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GateParams {
    /// The world the gate leads to.
    pub world: WorldIndex,
    /// The flag that says the gate is open.
    pub opened: GameFlag,
    /// The cutscene of the world's opening.
    pub opening_cutscene: i32,
}

/// Jolly Roger's Lagoon's gate.
pub const JRL_GATE_PARAMS: GateParams = GateParams {
    world: WorldIndex(3),
    opened: PROGRESS_OPENED_WORLD_JRL,
    opening_cutscene: 0x7D,
};
/// Witchyworld's gates.
pub const WW_GATES_PARAMS: GateParams = GateParams {
    world: WorldIndex(2),
    opened: PROGRESS_OPENED_WORLD_WW,
    opening_cutscene: 0x7C,
};
/// Grunty Industries' doors.
pub const GI_DOORS_PARAMS: GateParams = GateParams {
    world: WorldIndex(5),
    opened: PROGRESS_OPENED_WORLD_GI,
    opening_cutscene: 0x7F,
};

/// The placement value of the first of a pair of leaves.
pub const FIRST_LEAF_VARIANT: u32 = 0x33;

/// The creaking gates' local state: the seconds the creak's second sound waits (word 7).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GateCreak {
    /// The seconds left of the creak.
    pub timer: f32,
}

impl KindState for GateCreak {}

/// The first creak's sound and the second's (packed sounds).
const FIRST_CREAK: u32 = 0x6650_9D6D;
const SECOND_CREAK: u32 = 0x6650_9CA1;
/// The seconds the first creak lasts and the second.
const FIRST_CREAK_SECONDS: f32 = 1.5;
const SECOND_CREAK_SECONDS: f32 = 1.0;

/// The kinds of the group with the actor id each is registered under.
pub fn world_entry_doors_kinds<W: WorldEntryServices>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![
        (
            JRL_GATE,
            KindEntry {
                data: kind_data(500, 0x8080_0150),
                info: jrl_gate_info::<W>,
            },
        ),
        (
            MT_DOOR,
            KindEntry {
                data: kind_data(505, 0x8080_00E0),
                info: mt_door_info::<W>,
            },
        ),
        (
            WW_GATES,
            KindEntry {
                data: kind_data(511, 0x8080_01F0),
                info: witchyworld::ww_gate_info::<W>,
            },
        ),
        (
            GI_DOORS,
            KindEntry {
                data: kind_data(512, 0x8080_02B0),
                info: grunty_industries::gi_door_info::<W>,
            },
        ),
        (
            GI_LOCK,
            KindEntry {
                data: kind_data(512, 0x8080_03A0),
                info: grunty_industries::gi_lock_info::<W>,
            },
        ),
        (
            HFP_BARRIER,
            KindEntry {
                data: kind_data(508, 0x8080_01A4),
                info: barrier::hfp_barrier_info::<W>,
            },
        ),
        (
            GGM_BARRIER,
            KindEntry {
                data: kind_data(507, 0x8080_0194),
                info: barrier::ggm_barrier_info::<W>,
            },
        ),
        (
            TDL_BARRIER,
            KindEntry {
                data: kind_data(510, 0x8080_01A4),
                info: barrier::tdl_barrier_info::<W>,
            },
        ),
        (
            WORLD_OPENING,
            KindEntry {
                data: kind_data(627, 0x8080_0A04),
                info: opening::opening_info::<W>,
            },
        ),
    ]
}

/// Jolly Roger's gate's descriptor with the kind's hooks (the overlay's getter).
#[doc(alias = "chlagoonentrygate_entrypoint_0")]
pub fn jrl_gate_info<W: WorldEntryServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(creaking_gate_update::<W> as ActorHook<W>),
        first_update: Some(jrl_gate_first_update::<W> as ActorHook<W>),
        on_message: Some(door::on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// Mayahem Temple's door's descriptor with the kind's hooks (the overlay's getter).
#[doc(alias = "chmayaentrydoor_entrypoint_0")]
pub fn mt_door_info<W: WorldEntryServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(door::update::<W> as ActorHook<W>),
        first_update: Some(mt_door_first_update::<W> as ActorHook<W>),
        on_message: Some(door::on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// What the first update of a gate shares: sets the gate's flag when its world may open; then
/// either the cheat opens the gate (unless the world's opening cutscene runs): the gate starts
/// open, with no flag; or the gate follows its flag. The flag the door is built with.
fn gate_flag<W: WorldEntryServices>(
    world: &mut W,
    actor: ActorIndex,
    gate: &GateParams,
) -> Option<GameFlag> {
    if world.entrance_may_open(gate.world) {
        world.set_progress_flag(gate.opened);
    }
    if world.cheat_active(Cheat::OPEN_ALL_WORLDS) && !world.cutscene_runs(gate.opening_cutscene) {
        start_animation(world, actor, door::OPEN);
        None
    } else {
        Some(gate.opened)
    }
}

/// How far a leaf swings and which way: the first of a pair of leaves one way, the second the
/// other (`unk74_7` is the placement value).
pub fn is_first_leaf<W: ActorWorld>(world: &W, actor: ActorIndex) -> bool {
    world.actors().get(actor).behaviour.placement_value() == FIRST_LEAF_VARIANT
}

/// The first update of Jolly Roger's gate: built as a door that turns 150 degrees.
#[doc(alias = "func_80800000_chlagoonentrygate")]
pub fn jrl_gate_first_update<W: WorldEntryServices>(world: &mut W, actor: ActorIndex) {
    let flag = gate_flag(world, actor, &JRL_GATE_PARAMS);
    door::make_yaw(world, actor, -150.0, DoorOptions::NONE, flag);
    door::set_move_time(world, actor, 0.0);
}

/// Mayahem Temple's door: if its world's cutscene is not running and the world may open, the
/// flag is set; then the cheat opens the door (unless the second cutscene runs) or it follows the
/// flag; built as a door that slides down, scaled by the door's scale, and deleted once open.
#[doc(alias = "func_80800000_chmayaentrydoor")]
pub fn mt_door_first_update<W: WorldEntryServices>(world: &mut W, actor: ActorIndex) {
    /// The cutscenes the door asks for.
    const FIRST_CUTSCENE: i32 = 0x67;
    const OPENING_CUTSCENE: i32 = 0x7A;
    /// The slide: yaw, pitch and the distance per scale.
    const SLIDE: (f32, f32, f32) = (0.0, 90.0, 220.0);
    /// The sound preset of the door.
    const SOUND_PRESET: usize = 0xD;
    if !world.cutscene_runs(FIRST_CUTSCENE) && world.entrance_may_open(WorldIndex(0)) {
        world.set_progress_flag(PROGRESS_OPENED_WORLD_MT);
    }
    let flag =
        if world.cheat_active(Cheat::OPEN_ALL_WORLDS) && !world.cutscene_runs(OPENING_CUTSCENE) {
            start_animation(world, actor, door::OPEN);
            None
        } else {
            Some(PROGRESS_OPENED_WORLD_MT)
        };
    let scale = world.actors().get(actor).scale;
    let (yaw, pitch, distance) = SLIDE;
    door::make_sliding(
        world,
        actor,
        yaw,
        pitch,
        scale * distance,
        DoorOptions::DELETE_WHEN_OPEN,
        flag,
    );
    door::use_sound_preset(world, actor, SOUND_PRESET);
    door::set_move_time(world, actor, 0.0);
}

/// Whether the creak of the gate has begun (lifecycle bit 20, [`kind_latch`](bt_game_core::actors::framework::flags::LifecycleFlags::kind_latch)).
fn creak_started<W: ActorWorld>(world: &W, actor: ActorIndex) -> bool {
    world.actors().get(actor).lifecycle.kind_latch()
}

/// The update of Jolly Roger's gate and of Witchyworld's gates: while the gate opens (state 3)
/// it creaks, a long creak at first and a short one every second after; then the library's
/// update.
#[doc(alias = "func_8080008C_chlagoonentrygate")]
#[doc(alias = "func_808000B8_chwitchyentrygates")]
pub fn creaking_gate_update<W: WorldEntryServices>(world: &mut W, actor: ActorIndex) {
    if door::run::kind_state(world, actor) == door::OPENING {
        if !creak_started(world, actor) {
            world.play_packed_sound(FIRST_CREAK);
            world
                .actors_mut()
                .get_mut(actor)
                .lifecycle
                .set_kind_latch(true);
            local_mut::<W, GateCreak>(world, actor).timer = FIRST_CREAK_SECONDS;
        } else {
            let mut timer = local::<W, GateCreak>(world, actor).timer;
            let expired = world.frame_time().step_timer_or_expire(&mut timer);
            local_mut::<W, GateCreak>(world, actor).timer = timer;
            if expired {
                world.play_packed_sound(SECOND_CREAK);
                local_mut::<W, GateCreak>(world, actor).timer = SECOND_CREAK_SECONDS;
            }
        }
    }
    door::update(world, actor);
}

/// The marker of an actor.
///
/// # Panics
///
/// If the actor has none.
fn marker_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> MarkerId {
    world
        .actors()
        .get(actor)
        .marker
        .expect("the actor has a marker")
}

/// The message hook of the leaves that change their model when they are activated (Witchyworld's
/// gates and Grunty Industries' doors): the first model for the first of the pair, the second
/// for the other, with the animation asset the marker holds; then the library's.
pub fn leaf_on_message<W: WorldEntryServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
    models: [u16; 2],
) -> i32 {
    if message == Message::ACTIVATED {
        let model = models[usize::from(!is_first_leaf(world, actor))];
        let animation = world.markers().get(marker_of(world, actor)).animation;
        world.set_model(actor, model, animation);
    }
    door::on_message(world, actor, message, argument)
}

/// Marks the actor for deletion (`func_800FFAB0`; `Framework::mark_for_deletion`).
pub(super) fn mark_for_deletion<W: ActorWorld>(world: &mut W, actor: ActorIndex) {
    world.framework_mut().mark_for_deletion(actor);
}

/// Steps the actor's timer, which runs out at or below zero (`func_800D90A4` on the actor's
/// timer); whether it did.
pub(super) fn step_actor_timer_or_expire<
    W: ActorWorld + bt_game_core::actors::framework::world::EngineWorld,
>(
    world: &mut W,
    actor: ActorIndex,
) -> bool {
    let mut timer = world.actors().get(actor).timer;
    let expired = world.frame_time().step_timer_or_expire(&mut timer);
    world.actors_mut().get_mut(actor).timer = timer;
    expired
}
