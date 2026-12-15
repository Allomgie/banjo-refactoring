//! `world::mesh_fx::furnace_fire` (TU `ch/boiler/id.c`, wave 4d, unit `l6/furnace_fire`): the furnace fire of the boiler boss's
//! furnace (and of two other maps). The actor keeps three waves and a heat that goes off, heating, hot and cooling; each frame it
//! advances the waves and has the world run four kernels over the map model's mesh groups 0x3C to 0x3F (glow; glow and ripple;
//! ripple; glow, ripple and height). While it is hot, a main player standing on the hot floor gets a burn interrupt, particles and
//! a sound. The boiler boss (wave 5) heats and cools it with [`heat_furnace`] and [`cool_furnace`].
//!
//! | Original | Rust |
//! |---|---|
//! | `chboilerid_entrypoint_0` | [`furnace_fire_entry`] |
//! | `func_8080000C_chboilerid` | [`furnace_first_update`] |
//! | `func_80800128_chboilerid` | [`furnace_update`] (with the private `step_state` and `player_burns`) |
//! | `func_808003AC_chboilerid` | [`furnace_on_message`] |
//! | `func_808003EC_chboilerid` | [`furnace_on_remove`] |
//! | `func_80800418_chboilerid`, `func_80800440_chboilerid`, `func_80800468_chboilerid` | [`advance_wave`] with a [`FurnaceWave`] |
//! | `chboilerid_entrypoint_1` to `_4` (the kernels) | [`furnace_run`] with a [`FurnaceKernel`] |
//! | `func_80800700_chboilerid` | [`glow_vertex`] |
//! | `func_8080079C_chboilerid` | [`ripple_vertex`] |
//! | `func_8080084C_chboilerid` | [`ripple_at`] |
//! | `func_80800918_chboilerid` | [`height_vertex`] |
//! | `func_80800998_chboilerid` | [`furnace_idle`] |
//! | `chboilerid_entrypoint_5` | [`cool_furnace`] |
//! | `chboilerid_entrypoint_6` | [`heat_furnace`] |
//! | `func_80800C48_chboilerid` | [`link_boss`] |
//! | `func_80800CB0_chboilerid` | [`settings_row`] |
//!
//! Original globals: the three rows of settings (`D_80800D00_chboilerid`, 3 x 15 halfwords) and the fire colour
//! (`D_80800DFC_chboilerid`) are ROM content (D-11): the world holds them ([`FurnaceEnv::furnace_tables`]). The two sound scripts
//! and the particle script are the world's ([`FurnaceEnv::loop_sound`], [`FurnaceEnv::spawn_burn_particles`],
//! [`FurnaceEnv::play_burn_sound`]).
//!
//! The block 0 of the actor (0x64 bytes and the link at +0x60) is [`FurnaceFire`]; the link stays the kit's (the world holds its
//! bytes: [`FurnaceEnv::link_clear`], [`link_track`](FurnaceEnv::link_track), [`link_refresh`](FurnaceEnv::link_refresh)). The world
//! runs the kernels over the runs of a mesh group with [`furnace_run`] (G3: the original passes the kernel's address and the
//! marker of the actor to `_glid_entrypoint_0`).
//!
//! # Equivalence decisions
//!
//! - **The map is the low half of the word at +0x5C** (O10): the halfword at +0x5E, as the original stores it. The settings row is
//!   chosen by it.
//! - **The block is fetched where the original fetches it** (`func_80100094`): [`FurnaceEnv::furnace_block`] is asked once per
//!   original call, and [`FurnaceEnv::furnace_at`] reads the block it names without a call.
//! - **The ripple's conversions** truncate towards zero through a 32-bit integer (a value outside it stops, with the first texture
//!   coordinate of the vertex already stored) and keep the low 16 bits.
//!
//! # Glitch candidates (DEVIATIONS §1)
//!
//! - The update and the kernels use the block without a test: an actor without its block reads through NULL in the original. The
//!   world answers a block for every actor.
//! - `func_808003EC_chboilerid` has no `return` statement although it returns `s32`: its caller (the framework) ignores the result.

use crate::actors::framework::animation::playback::AnimationIndex;
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::kind::{ActorId, ActorInfo};
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::messages::Message;
use crate::actors::framework::world::{ActorWorld, MeshGroupsRef};
use crate::actors::player::{InterruptId, InterruptReply, PlayerSlot, TransformationMask};
use crate::subsystems::progress::GameFlag;
use crate::world::manager::MapId;
use crate::world::spatial::SurfaceFlags;
use bt_assets::model::N64Vertex;
use bt_core::math::color::{Rgb8, lerp_rgb8, scale_rgb8};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::trig::{cos_radians, normalize_radians};
use bt_core::math::vec3::{ShortVec3, Vec3, length, short_to_float};
use bt_core::math::wave::Wave;
use bt_core::time::countdown_step;

/// The furnace fire's actor id.
pub const FURNACE_FIRE: ActorId = ActorId(0x321);

/// The actor id of the boiler boss the furnace links itself to (`_subaddiefind_entrypoint_0(.., 0x118, -1, 0)`).
const BOILER_BOSS: i32 = 0x118;

/// The message that refreshes the link.
const REFRESH_LINK: Message = Message(0x95);

/// The progress flag the furnace's heat sets and clears (0x66F).
const HEAT_FLAG: GameFlag = GameFlag(0x66F);

/// The water type the player enters while the furnace heats ([`FurnaceEnv::enter_water`]).
const HEAT_WATER: i16 = 3;

/// The transformations that burn on the hot floor (the mask 0x601).
const BURNING: TransformationMask = TransformationMask(0x601);

/// The interrupt the player gets on the hot floor (0x51) and the reply that says it burns (2).
const BURN_INTERRUPT: InterruptId = InterruptId(0x51);
const BURN_REPLY: InterruptReply = InterruptReply(2);

/// The mesh groups the four kernels run over, in the order of the update.
const KERNEL_MESHES: [(i16, FurnaceKernel); 4] = [
    (0x3C, FurnaceKernel::Glow),
    (0x3D, FurnaceKernel::GlowAndRipple),
    (0x3E, FurnaceKernel::Ripple),
    (0x3F, FurnaceKernel::GlowRippleAndHeight),
];

/// How hot the furnace gets (seconds of heating the glow scales by), and the factor of the glow's blend.
const HEAT_MAX: f32 = 1.5;
const GLOW_BLEND: f32 = 0.666_666_7;

/// The periods of the three waves the first update makes.
const GLOW_PERIOD: f32 = 500.0;
const HEIGHT_PERIOD: f32 = 200.0;
const RIPPLE_PERIOD: f32 = 300.0;

/// The pulse of the glow: the range the glow wave maps into.
const PULSE_LOW: f32 = 0.6;
const PULSE_HIGH: f32 = 1.0;

/// T1. The furnace's state, the kind state of the actor (a six-bit field; the update has no branch for other values, which the raw
/// value keeps).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FurnaceState(pub AnimationIndex);

impl FurnaceState {
    /// Off: no loop sound, no heat.
    pub const OFF: Self = Self(AnimationIndex(1));
    /// Heating up: the heat rises to its maximum.
    pub const HEATING: Self = Self(AnimationIndex(2));
    /// Hot: the floor burns the player.
    pub const HOT: Self = Self(AnimationIndex(3));
    /// Cooling down: the heat runs out.
    pub const COOLING: Self = Self(AnimationIndex(4));
}

/// T2. One row of the settings (`BoilerSettings29`, 15 halfwords; ROM content): the targets and accelerations of the three waves
/// when the furnace is cool and when it is heated, and the three amounts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FurnaceSettings {
    /// The glow wave: the speed it starts with, its target and acceleration when cooling, its target and acceleration when heating.
    pub glow_wave: [i16; 4],
    /// The height wave (as the glow wave).
    pub height_wave: [i16; 4],
    /// The ripple wave (as the glow wave).
    pub ripple_wave: [i16; 4],
    /// The ripple's amplitude (column 12).
    pub ripple_amplitude: i16,
    /// The texture's shift (column 13).
    pub texture_shift: i16,
    /// The height's amplitude (column 14).
    pub height_amplitude: i16,
}

/// T3. The ROM content of `ch/boiler/id.c` the world holds: the three rows (the boiler's map, the Inferno's map, any other) and the
/// colour the glow blends towards.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FurnaceTables {
    /// `D_80800D00_chboilerid`.
    pub settings: [FurnaceSettings; 3],
    /// `D_80800DFC_chboilerid`.
    pub fire_color: Rgb8,
}

/// T4. The block 0 of the furnace fire (`data`, 0x64 bytes with the link at +0x60).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FurnaceFire {
    /// The glow wave (+0x00).
    pub glow_wave: Wave,
    /// How hot the furnace is, 0 to 1.5 (+0x1C).
    pub heat: f32,
    /// The ripple wave (+0x20).
    pub ripple_wave: Wave,
    /// The height wave (+0x3C).
    pub height_wave: Wave,
    /// How far the ripple shifts the texture coordinates (+0x58).
    pub texture_shift: i16,
    /// The ripple's amplitude (+0x5A).
    pub ripple_amplitude: i16,
    /// The height's amplitude (+0x5C).
    pub height_amplitude: i16,
    /// The map the furnace is on, the low half of the word at +0x5C (+0x5E).
    pub map: i16,
}

/// A block 0 of a furnace fire, as the world names it (the original's pointer that `func_80100094` hands out).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FurnaceBlock(pub usize);

/// T5. The four kernels over the mesh groups.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FurnaceKernel {
    /// `chboilerid_entrypoint_1`: the glow's colours.
    Glow,
    /// `chboilerid_entrypoint_2`: the glow and the ripple's texture shift.
    GlowAndRipple,
    /// `chboilerid_entrypoint_3`: the ripple's texture shift.
    Ripple,
    /// `chboilerid_entrypoint_4`: the glow, the ripple and the height.
    GlowRippleAndHeight,
}

/// T6. One of the three waves of the block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FurnaceWave {
    /// `func_80800418_chboilerid`: the glow wave.
    Glow,
    /// `func_80800440_chboilerid`: the ripple wave.
    Ripple,
    /// `func_80800468_chboilerid`: the height wave.
    Height,
}

/// T7. Which columns of a row `apply_row` takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FurnacePhase {
    /// The first update: the periods and the first speeds.
    Start,
    /// Heating: the second pair of each wave.
    Heating,
    /// Cooling: the first pair of each wave.
    Cooling,
}

/// What the furnace fire asks of the rest of the game, one method per original callee that the oracle replaces by a stub (R-reach).
pub trait FurnaceEnv: ActorWorld {
    /// `func_80100094(actor, 0)`: the actor's block 0.
    fn furnace_block(&mut self, actor: ActorIndex) -> FurnaceBlock;
    /// The block a [`FurnaceBlock`] names (the memory behind the pointer; no call of the original).
    fn furnace_at(&mut self, block: FurnaceBlock) -> &mut FurnaceFire;
    /// The ROM content of the TU.
    fn furnace_tables(&self) -> &FurnaceTables;
    /// `func_800D8FF8`: the frame's time step in seconds (`func_800D9078` and `_mlwave_entrypoint_1` read the same).
    fn frame_delta(&mut self) -> f32;
    /// `func_800EA05C`: the map being played.
    fn current_map(&mut self) -> MapId;
    /// `_subaddielink_entrypoint_0` on a block's link (+0x60): no actor.
    fn link_clear(&mut self, block: FurnaceBlock);
    /// `_subaddielink_entrypoint_1` on a block's link: tracks the actor of a marker.
    fn link_track(&mut self, block: FurnaceBlock, marker: MarkerId);
    /// `_subaddielink_entrypoint_3` on a block's link: refreshes it.
    fn link_refresh(&mut self, block: FurnaceBlock);
    /// `_subaddiefind_entrypoint_0(actor + 4, 0x118, -1, 0)`: the marker of the first actor of an id near the actor's position, if
    /// any (`found->unk0`).
    fn find_actor_near(&mut self, actor: ActorIndex, id: i32) -> Option<MarkerId>;
    /// `func_80101FDC`: starts the animation (the kind state) of an actor.
    fn start_state(&mut self, actor: ActorIndex, index: AnimationIndex);
    /// `func_8010D254`: where the main player was at the sense's refresh.
    fn player_position(&mut self) -> Vec3;
    /// `_subaddieaudioloop_entrypoint_4(actor, 0, active, &D_80800DA4_chboilerid)`: keeps the loop sound going (or stops it).
    fn loop_sound(&mut self, actor: ActorIndex, active: bool);
    /// `func_800F54E4`: the main player's slot.
    fn main_player(&mut self) -> PlayerSlot;
    /// `func_800F6C5C`: whether the player is stable.
    fn player_is_stable(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F6478`: whether the player is noticeable.
    fn player_is_noticeable(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F64A4`: whether the player's transformation is one of a mask.
    fn player_has_transformation_in(
        &mut self,
        player: PlayerSlot,
        mask: TransformationMask,
    ) -> bool;
    /// `func_800F55FC`: the surface flags of the floor the player stands on.
    fn player_floor_flags(&mut self, player: PlayerSlot) -> SurfaceFlags;
    /// `func_800F7B9C`: sends the player an interrupt; its reply.
    fn send_interrupt(&mut self, player: PlayerSlot, interrupt: InterruptId) -> InterruptReply;
    /// `func_800BBCB8(position, 0, 1.0, 1, &D_80800DB0_chboilerid)`: the burn's particles.
    fn spawn_burn_particles(&mut self, position: &Vec3);
    /// `func_800C4AF0(position, &D_80800DE8_chboilerid)`: the burn's sound.
    fn play_burn_sound(&mut self, position: &Vec3);
    /// `func_800DA3B8`: stores a progress flag's value.
    fn store_progress_flag(&mut self, flag: GameFlag, value: i32);
    /// `func_800DA524`: clears a progress flag.
    fn clear_progress_flag(&mut self, flag: GameFlag);
    /// `func_800CF2D4`: the main player enters the water of a type.
    fn enter_water(&mut self, water: i16);
    /// `func_800CF494`: the main player leaves the water.
    fn leave_water(&mut self);
    /// `func_800BEA88(0)`: the mesh groups of the map model's layer 0.
    fn map_mesh_groups(&mut self) -> MeshGroupsRef;
    /// `_glid_entrypoint_0` with a kernel of the furnace: the world calls [`furnace_run`] for each run of the mesh group's vertices
    /// with the marker it was given.
    fn run_furnace_kernel(
        &mut self,
        groups: MeshGroupsRef,
        mesh: i16,
        kernel: FurnaceKernel,
        marker: MarkerId,
    );
    /// `func_80106790`: the actor of a marker.
    fn actor_of_marker(&mut self, marker: MarkerId) -> ActorIndex;
}

/// F1. The furnace fire's descriptor (`chboilerid_entrypoint_0`): its id and its hooks. The rest of the descriptor (the standard
/// alternative update, draw and spawn, the sizes and flags) is initialised data of the build.
#[doc(alias = "chboilerid_entrypoint_0")]
pub fn furnace_fire_entry<W: FurnaceEnv>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: FURNACE_FIRE,
        update: Some(furnace_update::<W>),
        on_remove: Some(furnace_on_remove::<W>),
        first_update: Some(furnace_first_update::<W>),
        on_message: Some(furnace_on_message::<W>),
        ..ActorInfo::default()
    }
}

/// F16. `func_80800CB0_chboilerid`: the row of the settings a map uses: 0 for the boiler's map (0xD1), 1 for the Inferno's (0xE7),
/// 2 for any other.
#[doc(alias = "func_80800CB0_chboilerid")]
pub fn settings_row(map: i16) -> usize {
    match map {
        0xD1 => 0,
        0xE7 => 1,
        _ => 2,
    }
}

/// H3. One row of the settings applied to a block: the three waves first (the glow, then the height, then the ripple, as the
/// original does), then the three amounts.
fn apply_row(fire: &mut FurnaceFire, row: &FurnaceSettings, phase: FurnacePhase) {
    let column = |values: &[i16; 4], offset: usize| {
        (f32::from(values[offset]), f32::from(values[offset + 1]))
    };
    match phase {
        FurnacePhase::Start => {
            fire.glow_wave = Wave::new(GLOW_PERIOD, f32::from(row.glow_wave[0]));
            fire.height_wave = Wave::new(HEIGHT_PERIOD, f32::from(row.height_wave[0]));
            fire.ripple_wave = Wave::new(RIPPLE_PERIOD, f32::from(row.ripple_wave[0]));
        }
        FurnacePhase::Heating | FurnacePhase::Cooling => {
            // The heating pair of each wave is the second pair of its columns, the cooling pair the first.
            let offset = if phase == FurnacePhase::Heating { 2 } else { 0 };
            let (glow, glow_step) = column(&row.glow_wave, offset);
            fire.glow_wave.set_target(glow, glow_step);
            let (height, height_step) = column(&row.height_wave, offset);
            fire.height_wave.set_target(height, height_step);
            let (ripple, ripple_step) = column(&row.ripple_wave, offset);
            fire.ripple_wave.set_target(ripple, ripple_step);
        }
    }
    fire.texture_shift = row.texture_shift;
    fire.ripple_amplitude = row.ripple_amplitude;
    fire.height_amplitude = row.height_amplitude;
}

/// F15. `func_80800C48_chboilerid`: links the furnace to the boiler boss when there is one (actor 0x118 near it), else clears the
/// link. Returns whether it found the boss (the first update ignores it).
#[doc(alias = "func_80800C48_chboilerid")]
pub fn link_boss<W: FurnaceEnv>(world: &mut W, actor: ActorIndex) -> bool {
    let block = world.furnace_block(actor);
    match world.find_actor_near(actor, BOILER_BOSS) {
        Some(marker) => {
            world.link_track(block, marker);
            true
        }
        None => {
            world.link_clear(block);
            false
        }
    }
}

/// F2. `func_8080000C_chboilerid`: the first update: the map, the link, no heat, the three waves at their first speeds and the
/// three amounts of the map's row; the heat's progress flag is cleared.
#[doc(alias = "func_8080000C_chboilerid")]
pub fn furnace_first_update<W: FurnaceEnv>(world: &mut W, actor: ActorIndex) {
    let block = world.furnace_block(actor);
    let map = world.current_map().0 as i16;
    world.furnace_at(block).map = map;
    world.link_clear(block);
    link_boss(world, actor);
    world.furnace_at(block).heat = 0.0;
    let row = world.furnace_tables().settings[settings_row(map)];
    apply_row(world.furnace_at(block), &row, FurnacePhase::Start);
    world.clear_progress_flag(HEAT_FLAG);
}

/// H2. Whether the main player burns: stable, noticeable, one of the burning transformations, on a hot floor, and the interrupt
/// answered with the burn's reply. Each test runs only if the ones before it held.
fn player_burns<W: FurnaceEnv>(world: &mut W, player: PlayerSlot) -> bool {
    world.player_is_stable(player)
        && world.player_is_noticeable(player)
        && world.player_has_transformation_in(player, BURNING)
        && world.player_floor_flags(player).0 & SurfaceFlags::HOT.0 != 0
        && world.send_interrupt(player, BURN_INTERRUPT) == BURN_REPLY
}

/// H1. The state's step of the update: heating raises the heat and turns hot at 1.5; hot counts the actor's timer down (the boss's
/// duration) and cools the furnace when it runs out, and burns the player on the hot floor; cooling counts the heat down and turns
/// the furnace off. Any other state does nothing.
fn step_state<W: FurnaceEnv>(
    world: &mut W,
    actor: ActorIndex,
    block: FurnaceBlock,
    position: &Vec3,
    delta: f32,
) {
    let state = FurnaceState(AnimationIndex(
        world.actors().get(actor).territory.kind_state(),
    ));
    if state == FurnaceState::HEATING {
        let fire = world.furnace_at(block);
        fire.heat += delta;
        if fire.heat >= HEAT_MAX {
            fire.heat = HEAT_MAX;
            world.start_state(actor, FurnaceState::HOT.0);
        }
    } else if state == FurnaceState::HOT {
        let player = world.main_player();
        let mut timer = world.actors().get(actor).timer;
        let run_out = countdown_step(&mut timer, delta);
        world.actors_mut().get_mut(actor).timer = timer;
        if run_out {
            cool_furnace(world, actor);
        }
        if player_burns(world, player) {
            world.spawn_burn_particles(position);
            world.play_burn_sound(position);
        }
    } else if state == FurnaceState::COOLING {
        let fire = world.furnace_at(block);
        if countdown_step(&mut fire.heat, delta) {
            fire.heat = 0.0;
            world.start_state(actor, FurnaceState::OFF.0);
            world.store_progress_flag(HEAT_FLAG, 0);
            world.leave_water();
        }
    }
}

/// F3. `func_80800128_chboilerid`: the update of each frame: the loop sound, the state's step, the three waves, and the four kernels
/// over the map's mesh groups 0x3C to 0x3F (the groups are asked again for each).
#[doc(alias = "func_80800128_chboilerid")]
pub fn furnace_update<W: FurnaceEnv>(world: &mut W, actor: ActorIndex) {
    let block = world.furnace_block(actor);
    let delta = world.frame_delta();
    let position = world.player_position();
    let active = world.actors().get(actor).territory.kind_state() != FurnaceState::OFF.0.0;
    if active || world.actors().get(actor).loop_sound.is_some() {
        world.loop_sound(actor, active);
    }
    step_state(world, actor, block, &position, delta);
    advance_wave(world, actor, FurnaceWave::Glow);
    advance_wave(world, actor, FurnaceWave::Ripple);
    advance_wave(world, actor, FurnaceWave::Height);
    furnace_idle(actor);
    let marker = world
        .actors()
        .get(actor)
        .marker
        .expect("furnace fire: the actor has no marker");
    for (mesh, kernel) in KERNEL_MESHES {
        let groups = world.map_mesh_groups();
        world.run_furnace_kernel(groups, mesh, kernel, marker);
    }
}

/// F4. `func_808003AC_chboilerid`: the message that refreshes the link (0x95) is answered with 1; any other with 0.
#[doc(alias = "func_808003AC_chboilerid")]
pub fn furnace_on_message<W: FurnaceEnv>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    if message == REFRESH_LINK {
        let block = world.furnace_block(actor);
        world.link_refresh(block);
        return 1;
    }
    0
}

/// F5. `func_808003EC_chboilerid`: when the furnace is removed, the heat's flag is cleared and the player leaves the water.
#[doc(alias = "func_808003EC_chboilerid")]
pub fn furnace_on_remove<W: FurnaceEnv>(world: &mut W, _actor: ActorIndex) {
    world.clear_progress_flag(HEAT_FLAG);
    world.leave_water();
}

/// F6. `func_80800418_chboilerid` (the glow wave), `func_80800440_chboilerid` (the ripple wave) and `func_80800468_chboilerid` (the
/// height wave): advances one wave of the actor's block by the frame's time step.
#[doc(alias = "func_80800418_chboilerid")]
#[doc(alias = "func_80800440_chboilerid")]
#[doc(alias = "func_80800468_chboilerid")]
pub fn advance_wave<W: FurnaceEnv>(world: &mut W, actor: ActorIndex, which: FurnaceWave) {
    let block = world.furnace_block(actor);
    let delta = world.frame_delta();
    let fire = world.furnace_at(block);
    match which {
        FurnaceWave::Glow => fire.glow_wave.update(delta),
        FurnaceWave::Ripple => fire.ripple_wave.update(delta),
        FurnaceWave::Height => fire.height_wave.update(delta),
    }
}

/// F7. `chboilerid_entrypoint_1` to `_4`: the kernel over one run of a mesh group's vertices (`src` read, `dst` written). The block
/// is the one of the actor of the marker.
///
/// # Panics
///
/// When the runs are of two lengths; with a message that starts with [`bt_core::math::float::FLOAT_TRAP`] where a conversion does
/// not fit (the stores before it are kept).
#[doc(alias = "chboilerid_entrypoint_1")]
#[doc(alias = "chboilerid_entrypoint_2")]
#[doc(alias = "chboilerid_entrypoint_3")]
#[doc(alias = "chboilerid_entrypoint_4")]
pub fn furnace_run<W: FurnaceEnv>(
    world: &mut W,
    kernel: FurnaceKernel,
    marker: MarkerId,
    src: &[N64Vertex],
    dst: &mut [N64Vertex],
) {
    assert_eq!(src.len(), dst.len(), "furnace fire: a run of two lengths");
    let actor = world.actor_of_marker(marker);
    let block = world.furnace_block(actor);
    let fire = *world.furnace_at(block);
    let color = world.furnace_tables().fire_color;
    let glows = kernel != FurnaceKernel::Ripple;
    let ripples = kernel != FurnaceKernel::Glow;
    let heightens = kernel == FurnaceKernel::GlowRippleAndHeight;
    for (input, output) in src.iter().zip(dst.iter_mut()) {
        if glows {
            glow_vertex(&fire, &color, input, output);
        }
        if ripples {
            ripple_vertex(&fire, input, output);
        }
        if heightens {
            height_vertex(&fire, input, output);
        }
    }
}

/// A vertex's position as the floats the kernels measure with.
fn position_of(vertex: &N64Vertex) -> Vec3 {
    let mut position = Vec3::ZERO;
    short_to_float(
        &mut position,
        &ShortVec3 {
            x: vertex.position[0],
            y: vertex.position[1],
            z: vertex.position[2],
        },
    );
    position
}

/// Stores a colour into the first three bytes of a vertex's colour when it goes out of scope, also while a conversion panics (the
/// channels the original has stored before it stops).
struct StoreColor<'a> {
    target: &'a mut [u8; 4],
    color: Rgb8,
}

impl Drop for StoreColor<'_> {
    fn drop(&mut self) {
        self.target[0] = self.color.r;
        self.target[1] = self.color.g;
        self.target[2] = self.color.b;
    }
}

/// F8. `func_80800700_chboilerid`: the glow of a vertex: its colour blended towards the fire colour by the heat, scaled by the glow
/// wave's pulse at the vertex's distance from the origin. The alpha is not touched.
#[doc(alias = "func_80800700_chboilerid")]
pub fn glow_vertex(fire: &FurnaceFire, fire_color: &Rgb8, src: &N64Vertex, dst: &mut N64Vertex) {
    let position = position_of(src);
    let pulse = fire
        .glow_wave
        .sample_at(length(&position), PULSE_LOW, PULSE_HIGH);
    let source = Rgb8 {
        r: src.color[0],
        g: src.color[1],
        b: src.color[2],
    };
    let mut blended = Rgb8::default();
    lerp_rgb8(&mut blended, &source, fire_color, fire.heat * GLOW_BLEND);
    let mut out = StoreColor {
        color: Rgb8 {
            r: dst.color[0],
            g: dst.color[1],
            b: dst.color[2],
        },
        target: &mut dst.color,
    };
    scale_rgb8(&mut out.color, &blended, pulse);
}

/// F10. `func_8080084C_chboilerid`: how far the ripple moves a vertex along x and z: the ripple wave's cosine at the vertex's
/// distance from the origin, times the amplitude and the wave's radians per unit, spread along the vertex's direction (along its x
/// and z as they are at the origin).
#[doc(alias = "func_8080084C_chboilerid")]
pub fn ripple_at(fire: &FurnaceFire, src: &N64Vertex) -> [f32; 2] {
    let position = position_of(src);
    let distance = length(&position);
    let angle =
        normalize_radians(fire.ripple_wave.radians_per_unit * (distance - fire.ripple_wave.phase));
    let ripple =
        cos_radians(angle) * f32::from(fire.ripple_amplitude) * fire.ripple_wave.radians_per_unit;
    if distance != 0.0 {
        let scale = ripple / distance;
        [position.x * scale, position.z * scale]
    } else {
        [position.x * ripple, position.z * ripple]
    }
}

/// F9. `func_8080079C_chboilerid`: the ripple of a vertex: both texture coordinates move by the shift times the ripple (the first is
/// stored before the second is converted).
#[doc(alias = "func_8080079C_chboilerid")]
pub fn ripple_vertex(fire: &FurnaceFire, src: &N64Vertex, dst: &mut N64Vertex) {
    let offset = ripple_at(fire, src);
    let shift = f32::from(fire.texture_shift);
    let u = truncate_to_i32(f32::from(src.texture[0]) + shift * offset[0]);
    dst.texture[0] = u as i16;
    let v = truncate_to_i32(f32::from(src.texture[1]) + shift * offset[1]);
    dst.texture[1] = v as i16;
}

/// F11. `func_80800918_chboilerid`: the height of a vertex: the height wave sampled at the vertex's distance from the origin, between
/// 0 and the height amplitude, added to its height.
#[doc(alias = "func_80800918_chboilerid")]
pub fn height_vertex(fire: &FurnaceFire, src: &N64Vertex, dst: &mut N64Vertex) {
    let position = position_of(src);
    let height =
        fire.height_wave
            .sample_at(length(&position), 0.0, f32::from(fire.height_amplitude));
    dst.position[1] = src.position[1].wrapping_add(truncate_to_i32(height) as i16);
}

/// F12. `func_80800998_chboilerid`: nothing (the update calls it between the waves and the kernels).
#[doc(alias = "func_80800998_chboilerid")]
pub fn furnace_idle(_actor: ActorIndex) {}

/// F13. `chboilerid_entrypoint_5`: the boss cools the furnace: unless it is off or already cooling, the three waves aim at their
/// cooling targets, the amounts are the row's, and the furnace starts cooling.
#[doc(alias = "chboilerid_entrypoint_5")]
pub fn cool_furnace<W: FurnaceEnv>(world: &mut W, actor: ActorIndex) {
    let block = world.furnace_block(actor);
    let state = FurnaceState(AnimationIndex(
        world.actors().get(actor).territory.kind_state(),
    ));
    if state != FurnaceState::OFF && state != FurnaceState::COOLING {
        let map = world.furnace_at(block).map;
        let row = world.furnace_tables().settings[settings_row(map)];
        apply_row(world.furnace_at(block), &row, FurnacePhase::Cooling);
        world.start_state(actor, FurnaceState::COOLING.0);
    }
}

/// F14. `chboilerid_entrypoint_6`: the boss heats the furnace for a duration (the actor's timer): unless it is already heating or hot,
/// the three waves aim at their heating targets, the amounts are the row's, the furnace starts heating, the heat's flag is stored
/// and the player enters the water of type 3.
#[doc(alias = "chboilerid_entrypoint_6")]
pub fn heat_furnace<W: FurnaceEnv>(world: &mut W, actor: ActorIndex, duration: f32) {
    let block = world.furnace_block(actor);
    world.actors_mut().get_mut(actor).timer = duration;
    let state = FurnaceState(AnimationIndex(
        world.actors().get(actor).territory.kind_state(),
    ));
    if state != FurnaceState::HOT && state != FurnaceState::HEATING {
        let map = world.furnace_at(block).map;
        let row = world.furnace_tables().settings[settings_row(map)];
        apply_row(world.furnace_at(block), &row, FurnacePhase::Heating);
        world.start_state(actor, FurnaceState::HEATING.0);
        world.store_progress_flag(HEAT_FLAG, 1);
        world.enter_water(HEAT_WATER);
    }
}

#[cfg(test)]
mod tests;
