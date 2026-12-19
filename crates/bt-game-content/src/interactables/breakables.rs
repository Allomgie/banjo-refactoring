//! The breakables' library: the steps that the things the player breaks repeat around the exploder
//! (`overlays/ch/exploder.c`, `bt_game_core::subsystems::effects::exploder`).
//!
//! A breakable waits for the message that breaks it (a shot, a touch), sets the exploder off at the
//! actor or at a point in front of it, and answers the exploder's message (`EXPLODED`) by tuning it,
//! bursting particles, playing a sound and setting a game flag. The library holds the three steps
//! that repeat ([`destroyed_exploder`], [`explode_ahead`], [`burst`]) and the services every
//! breakable of the group reaches ([`BreakServices`]); the kinds that are only one or two hooks
//! around them are the modules next to it: [`code_chamber_door`](super::code_chamber_door),
//! [`cracked_arch_wall`](super::cracked_arch_wall), [`talon_torpedo_wall`](super::talon_torpedo_wall),
//! [`ufo_exterior_door`](super::ufo_exterior_door),
//! [`cave_of_horrors_doors`](super::cave_of_horrors_doors),
//! [`loggo_breakable`](super::loggo_breakable),
//! [`spiral_mountain_egg_grate`](super::spiral_mountain_egg_grate),
//! [`talon_torpedo_boulder`](super::talon_torpedo_boulder),
//! [`mumbo_skull`](super::mumbo_skull), [`exploding_chain_links`](super::exploding_chain_links),
//! [`hfp_stone_building`], [`poster`](super::poster) and
//! [`roof_breakables`](super::roof_breakables).
//!
//! The library has no original function of its own: each helper stands for the statements that
//! the members repeat inline.
//!
//! - **\[D\] The services are one narrow trait.** [`BreakServices`] has one method per callee of the
//!   group's kinds that leaves the content (R-reach): the oracle replaces each by the stub of its
//!   original, and the worlds that have the wave-4 traits behind them satisfy it by the blanket
//!   implementation at the end of this file. A bundle of the wave-4 traits themselves would make
//!   the adapter implement about five hundred methods it never reaches.
//! - **\[D\] The members' hooks are `pub`** so that the oracle's adapters reach them (as the core's
//!   kinds do); the descriptors name them.

use crate::state::ContentWorld;
use bt_core::math::vec3::{Vec3, add_assign_xz_direction, copy};
use bt_game_core::actors::framework::KindEntry;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::ActorId;
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::world::{
    ActorWorld, EmitterSetting, ParticleScriptRef, SoundScriptRef,
};
use bt_game_core::actors::player::{AttackKind, ControlLock, PlayerSlot};
use bt_game_core::subsystems::camera::pod::PodFlags;
use bt_game_core::subsystems::effects::exploder::kind::ExploderOptions;
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::manager::MapId;
use bt_game_core::world::scene::DrawLayer;
use bt_render::gfx::display_list::DisplayList;
use bt_render::particles::manager::EmitterId;

pub mod hfp_stone_building;

/// The sound call that ends a burst: the two the group's kinds make.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BreakSound {
    /// A one-shot sound of the actor, at its position (`_subaddieaudioquick_entrypoint_2`).
    OneShot(SoundScriptRef),
    /// A sound script run on a new source at the position (`func_800C4AF0`).
    Script(SoundScriptRef),
}

/// What the breakables reach of the rest of the game: one method per callee that leaves the
/// content, named after what it does, with the original's name in its documentation.
pub trait BreakServices: ActorWorld + ContentWorld {
    /// The exploder that sent the message in flight: `func_80106790(func_80101080())`.
    fn exploder_of_message(&mut self) -> ActorIndex;

    /// Starts an explosion of `source` centred on `position` (`chexploder_entrypoint_3`).
    fn explode(&mut self, source: ActorIndex, position: &Vec3, options: ExploderOptions);

    /// Sets the range of the speed the pieces are thrown with (`chexploder_entrypoint_6`).
    fn set_exploder_speed(&mut self, exploder: ActorIndex, min: f32, max: f32);

    /// Sets the shown state of a section of the exploded model (`chexploder_entrypoint_9`).
    fn set_exploder_section(&mut self, exploder: ActorIndex, index: i32, shown: i32);

    /// Sets the radius of the pieces' collision sphere (`chexploder_entrypoint_12`).
    fn set_exploder_radius(&mut self, exploder: ActorIndex, radius: i32);

    /// Sets the impact sound of the pieces (`chexploder_entrypoint_13`).
    fn set_exploder_impact_sound(&mut self, exploder: ActorIndex, sound: i32);

    /// Sets how often a piece may bounce (`chexploder_entrypoint_14`).
    fn set_exploder_max_bounces(&mut self, exploder: ActorIndex, bounces: i32);

    /// Whether a game flag is set (`func_800DA298`).
    fn progress_flag(&mut self, flag: GameFlag) -> bool;

    /// Sets a game flag (`func_800DA544`).
    fn set_progress_flag(&mut self, flag: GameFlag);

    /// Sets or clears a game flag by a truth value (`func_800DA3B8`).
    fn store_progress_flag(&mut self, flag: GameFlag, value: bool);

    /// Clears a game flag (`func_800DA524`).
    fn clear_progress_flag(&mut self, flag: GameFlag);

    /// Marks an actor for deletion (`func_800FFAB0`).
    fn mark_for_deletion(&mut self, actor: ActorIndex);

    /// Marks the actor of a marker for deletion (`func_800FFA88`).
    fn mark_marker_for_deletion(&mut self, marker: MarkerId);

    /// The actor a marker belongs to (`func_80106790`).
    fn actor_of_marker(&mut self, marker: MarkerId) -> ActorIndex;

    /// Tints the actor's model with the map's ambient light (`_subaddiefade_entrypoint_14`).
    fn set_tint_from_ambient(&mut self, actor: ActorIndex);

    /// Makes the actor's prop solid (`func_8010A63C`).
    fn set_prop_flag(&mut self, actor: ActorIndex);

    /// Puts the actor's marker on a draw layer (`func_8010A800`).
    fn set_draw_layer(&mut self, actor: ActorIndex, layer: DrawLayer);

    /// Gives the actor a model and an animation asset (`func_80103140`).
    fn set_model(&mut self, actor: ActorIndex, model: u16, animation: u16);

    /// Copies the actor's yaw to its marker (`func_80103014`).
    fn sync_marker_rotation(&mut self, actor: ActorIndex);

    /// Shakes the actor (`_subaddieDll_entrypoint_7`).
    fn shake(&mut self, actor: ActorIndex, amount: i32);

    /// The first actor of an id (`_subaddiefind_entrypoint_2`).
    fn first_of_id(&mut self, id: ActorId) -> Option<ActorIndex>;

    /// Runs a particle script (`func_800BABB8`).
    fn run_particle_script(
        &mut self,
        emitter: EmitterId,
        position: Option<&Vec3>,
        point: Option<&Vec3>,
        scale: f32,
        script: ParticleScriptRef,
    ) -> EmitterId;

    /// Runs a particle script at a position with a count (`func_800BBCB8`).
    fn create_from_script(
        &mut self,
        position: &Vec3,
        point: Option<&Vec3>,
        scale: f32,
        count: i32,
        script: ParticleScriptRef,
    );

    /// A new emitter with room for `capacity` particles (`func_800B53A4`).
    fn add_emitter(&mut self, capacity: i32) -> EmitterId;

    /// One setter of an emitter (`func_800BA930`).
    fn configure_emitter(&mut self, emitter: EmitterId, setting: EmitterSetting);

    /// Spawns particles of an emitter (`func_800BA22C`).
    fn spawn_particles(&mut self, emitter: EmitterId, count: i32);

    /// Plays a one-shot sound of an actor, at a position
    /// (`_subaddieaudioquick_entrypoint_2`).
    fn play_one_shot(&mut self, actor: ActorIndex, position: &Vec3, sound: SoundScriptRef);

    /// Runs a sound script on a new source at a position (`func_800C4AF0`).
    fn play_sound_script(&mut self, position: &Vec3, script: SoundScriptRef);

    /// Starts a camera shake (`func_800E15CC`).
    fn start_shake(&mut self, axis: i32, amplitude: f32, decay: f32);

    /// Starts a constant rumble of a controller (`func_80018820`).
    fn start_rumble(&mut self, channel: usize, intensity: f32, duration: f32);

    /// A random float between two bounds, from the primary stream (`func_800DC178`).
    fn next_float_in(&mut self, low: f32, high: f32) -> f32;

    /// The main player's slot (`func_800F54E4`).
    fn main_player(&mut self) -> PlayerSlot;

    /// Whether the slot holds a player in play (`func_800F6438`).
    fn is_present(&mut self, player: PlayerSlot) -> bool;

    /// Where a player is (`func_800F5A00`).
    fn player_position_of(&mut self, player: PlayerSlot) -> Vec3;

    /// The attack a player makes on a target (`func_800F52B8`).
    fn attack_on(&mut self, player: PlayerSlot, target: Option<MarkerId>) -> AttackKind;

    /// Pushes a control lock on a player with a target (`func_800F8300`).
    fn set_control_lock_at(&mut self, player: PlayerSlot, lock: ControlLock, target: Option<&Vec3>);

    /// Whether the player is in play and inside the upright cylinder around a centre
    /// (`func_8010CB0C`).
    fn player_within_cylinder(&mut self, centre: &Vec3, radius: i32, top: i32, bottom: i32)
    -> bool;

    /// Whether the ending cutscene runs (`_glcutDll_entrypoint_20`).
    fn ending_cutscene_runs(&mut self) -> bool;

    /// The map the game is in (`func_800EA05C`).
    fn current_map(&mut self) -> MapId;

    /// Sets the model variant of a part of the map (`func_800BF744`).
    fn set_map_part(&mut self, part: i32, value: i32);

    /// Starts a camera pod that follows the node camera of a shot (`_capod_entrypoint_13`).
    fn enter_pod_with_node_camera(
        &mut self,
        track: Option<MarkerId>,
        target: Option<MarkerId>,
        node: i32,
        flags: PodFlags,
    );

    /// The vector register after a message (`func_80101038`).
    fn reply_vector(&mut self) -> Vec3;

    /// The rotation of the current view (`func_800E3A58`).
    fn current_view_rotation(&mut self) -> Vec3;

    /// Sets the shown state of a part of the model being drawn (`func_800DF744`).
    fn set_part_selector(&mut self, part: i32, value: i32);

    /// Scales the next model drawn on each axis (`func_800DF500`).
    fn set_extra_scale(&mut self, x: f32, y: f32, z: f32);

    /// Draws the actor's model in the standard way (`func_80101870`).
    fn draw_standard(&mut self, actor: ActorIndex, list: &mut DisplayList);
}

/// What the kinds of the breakables' group need: the library's services, from the actors to the
/// content's state.
pub trait BreakablesWorld: BreakServices {}

impl<W: BreakServices> BreakablesWorld for W {}

/// The sixteen kinds of the unit with the actor id each is registered under (the
/// positions of their getters in the original's table, `ge/markersDll.c`, from
/// id `0xB6`), in the order of the module list.
pub fn breakables_kinds<W: BreakablesWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    use super::{
        cave_of_horrors_doors, code_chamber_door, cracked_arch_wall, exploding_chain_links,
        loggo_breakable, mumbo_skull::decor, mumbo_skull::fake_wall, poster, roof_breakables,
        spiral_mountain_egg_grate, talon_torpedo_boulder, talon_torpedo_wall, ufo_exterior_door,
    };
    vec![
        (ActorId(0x110), code_chamber_door::entry()),
        (ActorId(0x12B), cracked_arch_wall::entry()),
        (ActorId(0x499), talon_torpedo_wall::entry()),
        (ActorId(0x49A), ufo_exterior_door::entry()),
        (ActorId(0x14C), cave_of_horrors_doors::entry()),
        (ActorId(0x436), loggo_breakable::entry()),
        (ActorId(0x4FA), spiral_mountain_egg_grate::entry()),
        (ActorId(0x472), talon_torpedo_boulder::entry()),
        (ActorId(0x280), fake_wall::entry()),
        (ActorId(0x495), fake_wall::anchor_entry()),
        (ActorId(0x463), decor::entry()),
        (ActorId(0x473), exploding_chain_links::entry()),
        (ActorId(0x4A4), hfp_stone_building::entry()),
        (ActorId(0x4ED), poster::entry()),
        (ActorId(0x28B), roof_breakables::piece_entry()),
        (ActorId(0x3F2), roof_breakables::panel_entry()),
    ]
}

/// The exploder the message in flight came from.
#[doc(alias = "func_80106790")]
#[doc(alias = "func_80101080")]
pub fn destroyed_exploder<W: BreakablesWorld>(world: &mut W) -> ActorIndex {
    world.exploder_of_message()
}

/// Starts an explosion of `actor` at a point `distance` ahead of it along its yaw, `rise` above
/// its position when it has one; answers the point.
///
/// The rise is an option: the kinds without one do not add 0.0 (a height of -0.0 stays -0.0).
pub fn explode_ahead<W: BreakablesWorld>(
    world: &mut W,
    actor: ActorIndex,
    distance: f32,
    rise: Option<f32>,
    options: ExploderOptions,
) -> Vec3 {
    let (position, yaw) = {
        let this = world.actors().get(actor);
        (this.position, this.rotation.y)
    };
    let mut point = Vec3::ZERO;
    copy(&mut point, &position);
    if let Some(rise) = rise {
        point.y += rise;
    }
    add_assign_xz_direction(&mut point, yaw, distance);
    world.explode(actor, &point, options);
    point
}

/// The particles and the sound a breakable ends with: `particles` at the actor's position, at
/// `scale`, then the sound.
pub fn burst<W: BreakablesWorld>(
    world: &mut W,
    actor: ActorIndex,
    scale: f32,
    particles: ParticleScriptRef,
    sound: BreakSound,
) {
    let position = world.actors().get(actor).position;
    world.run_particle_script(
        EmitterId::default(),
        Some(&position),
        Some(&position),
        scale,
        particles,
    );
    match sound {
        BreakSound::OneShot(script) => world.play_one_shot(actor, &position, script),
        BreakSound::Script(script) => world.play_sound_script(&position, script),
    }
}
