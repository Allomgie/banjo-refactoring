//! The breakable roof piece and the roof panels of Grunty Industries' roof (the part of
//! `overlays/ch/factory/roofbits.c`, overlay `chfactoryroofbits`, that breaks; the rest of the
//! translation unit is the roof's doors and switches, `interactables::roof_doors`). The piece
//! explodes; the panels burst particles by what hit them, each with a position, a scale and a
//! pitch of its own by its placement.

use super::breakables::{BreakSound, BreakablesWorld, burst, destroyed_exploder, explode_ahead};
use crate::interactables::kind_data;
use bt_core::math::vec3::{Vec3, set};
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::deferred::word_marker;
use bt_game_core::actors::framework::draw::DrawHook;
use bt_game_core::actors::framework::kind::{ActorId, ActorInfo};
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::world::{EmitterSetting, ParticleScriptRef, SoundScriptRef};
use bt_game_core::actors::framework::{KindEntry, KindState, local, local_mut};
use bt_game_core::subsystems::effects::exploder::kind::ExploderOptions;
use bt_game_core::subsystems::progress::GameFlag;
use bt_render::gfx::display_list::DisplayList;

/// The flag that stays set once the roof piece is broken.
pub const PIECE_BROKEN: GameFlag = GameFlag(0x196);

/// The actor whose hit makes the panels burst the most.
pub const BIG_BURST_ATTACKER: ActorId = ActorId(0x15D);

/// Where the roof piece stands.
const PIECE_POSITION: (f32, f32, f32) = (-1124.0, 9002.0, 1596.0);

/// The options of the explosion: shake and detach the source.
const EXPLOSION: ExploderOptions = ExploderOptions(0xC);

/// How far in front of the piece and how far below its position the explosion is centred.
const EXPLOSION_DISTANCE: f32 = -150.0;
const EXPLOSION_RISE: f32 = -50.0;

/// The speed range of the pieces.
const PIECE_SPEED: (f32, f32) = (600.0, 800.0);

/// The panels' bursts: the particles emitted and the scale of the script, by what hit them.
const BIG_BURST: (i32, f32) = (32, 0.5);
const MEDIUM_BURST: (i32, f32) = (16, 1.0);
const SMALL_BURST: (i32, f32) = (8, 1.25);

/// The velocity box of the big burst: the lower and the upper corner.
const BIG_BURST_BOX: ([i16; 3], [i16; 3]) = ([-200, 400, -200], [200, 800, 200]);

/// A panel's own words: the extra scale of its model (the words 4 to 6 of its local block).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RoofPanel {
    /// The scale along each axis, on top of the actor's.
    pub extra_scale: Vec3,
}

impl KindState for RoofPanel {}

/// What a panel is placed with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoofPanelRow {
    /// The placement the row is for.
    pub placement: u32,
    /// The flag that stays set once the panel is broken.
    pub flag: GameFlag,
    /// Where the panel is.
    pub position: Vec3,
    /// The extra scale of its model.
    pub extra_scale: Vec3,
    /// Its pitch.
    pub pitch: f32,
}

/// The panels, by placement: three roofs, two sides and a tower.
const PANELS: [RoofPanelRow; 5] = [
    RoofPanelRow {
        placement: 0x4B,
        flag: GameFlag(0x197),
        position: Vec3::new(-1397.0, 8063.0, -632.0),
        extra_scale: Vec3::new(0.94, 0.73, 1.0),
        pitch: 312.0,
    },
    RoofPanelRow {
        placement: 0x4C,
        flag: GameFlag(0x198),
        position: Vec3::new(174.0, 8066.0, -1017.0),
        extra_scale: Vec3::new(0.94, 0.73, 1.0),
        pitch: 312.0,
    },
    RoofPanelRow {
        placement: 0x4D,
        flag: GameFlag(0x199),
        position: Vec3::new(-1138.0, 2148.0, 2300.0),
        extra_scale: Vec3::new(1.8, 1.8, 1.8),
        pitch: 0.0,
    },
    RoofPanelRow {
        placement: 0x4E,
        flag: GameFlag(0x19A),
        position: Vec3::new(2303.0, 2143.0, -376.0),
        extra_scale: Vec3::new(1.8, 1.8, 1.8),
        pitch: 0.0,
    },
    RoofPanelRow {
        placement: 0xE,
        flag: GameFlag(0x19B),
        position: Vec3::new(2645.0, 1494.0, 2645.0),
        extra_scale: Vec3::new(1.14, 1.0, 1.0),
        pitch: 0.0,
    },
];

/// The roof's ROM content: the particles and the sounds of the piece and of the panels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RoofBreakablesData {
    /// `D_80800920_chfactoryroofbits`: the piece's debris.
    pub piece_particles: ParticleScriptRef,
    /// `D_80800968_chfactoryroofbits`: the piece's sound.
    pub piece_sound: SoundScriptRef,
    /// `D_808009BC_chfactoryroofbits`: the panels' debris.
    pub panel_particles: ParticleScriptRef,
    /// `D_808009FC_chfactoryroofbits`: the panels' sound.
    pub panel_sound: SoundScriptRef,
}

/// The piece's entry for the registry.
pub fn piece_entry<W: BreakablesWorld>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(578, 0x80800974),
        info: piece_info::<W>,
    }
}

/// The piece's descriptor: its hooks.
#[doc(alias = "chfactoryroofbits_entrypoint_0")]
pub fn piece_info<W: BreakablesWorld>() -> ActorInfo<W> {
    ActorInfo {
        first_update: Some(piece_first_update::<W>),
        on_message: Some(piece_on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The panel's entry for the registry.
pub fn panel_entry<W: BreakablesWorld>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(578, 0x80800A08),
        info: panel_info::<W>,
    }
}

/// The panel's descriptor: its hooks.
#[doc(alias = "chfactoryroofbits_entrypoint_1")]
pub fn panel_info<W: BreakablesWorld>() -> ActorInfo<W> {
    let draw: DrawHook<W> = panel_draw::<W>;
    ActorInfo {
        draw: Some(draw),
        first_update: Some(panel_first_update::<W>),
        on_message: Some(panel_on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The piece is put in its place.
#[doc(alias = "func_80800000_chfactoryroofbits")]
pub fn piece_first_update<W: BreakablesWorld>(world: &mut W, actor: ActorIndex) {
    set(
        &mut world.actors_mut().get_mut(actor).position,
        PIECE_POSITION.0,
        PIECE_POSITION.1,
        PIECE_POSITION.2,
    );
}

/// A shot breaks the piece; the exploder's message finishes it.
#[doc(alias = "func_8080003C_chfactoryroofbits")]
pub fn piece_on_message<W: BreakablesWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    match message {
        Message::SHOT => {
            explode_ahead(
                world,
                actor,
                EXPLOSION_DISTANCE,
                Some(EXPLOSION_RISE),
                EXPLOSION,
            );
        }
        Message::EXPLODED => piece_destroyed(world, actor),
        _ => return 0,
    }
    1
}

/// The piece broke: the pieces' speed, the flag, the debris and the sound.
#[doc(alias = "func_808000D4_chfactoryroofbits")]
pub fn piece_destroyed<W: BreakablesWorld>(world: &mut W, actor: ActorIndex) {
    let exploder = destroyed_exploder(world);
    world.set_exploder_speed(exploder, PIECE_SPEED.0, PIECE_SPEED.1);
    world.set_progress_flag(PIECE_BROKEN);
    let data = world.content().interactables.roof_breakables;
    let scale = world.actors().get(actor).scale;
    burst(
        world,
        actor,
        scale,
        data.piece_particles,
        BreakSound::OneShot(data.piece_sound),
    );
}

/// The row of a placement; none for a placement that has no panel.
#[doc(alias = "func_8080015C_chfactoryroofbits")]
pub fn panel_row(placement: u32) -> Option<&'static RoofPanelRow> {
    PANELS.iter().find(|row| row.placement == placement)
}

/// The flag of a panel's placement (0 for a placement without a row, as the original).
fn panel_flag(placement: u32) -> GameFlag {
    panel_row(placement).map_or(GameFlag(0), |row| row.flag)
}

/// Puts the panel where its placement says (its position, extra scale and pitch) and answers
/// whether it is to go away: its flag is set, or its placement has no row.
#[doc(alias = "func_808001C0_chfactoryroofbits")]
pub fn place_panel<W: BreakablesWorld>(world: &mut W, actor: ActorIndex) -> bool {
    let placement = world.actors().get(actor).ids.placement();
    let Some(row) = panel_row(placement) else {
        return true;
    };
    {
        let this = world.actors_mut().get_mut(actor);
        this.position = row.position;
        this.rotation.x = row.pitch;
    }
    local_mut::<W, RoofPanel>(world, actor).extra_scale = row.extra_scale;
    world.progress_flag(row.flag)
}

/// A panel that is broken, or has no row, goes away.
#[doc(alias = "func_808003C4_chfactoryroofbits")]
pub fn panel_first_update<W: BreakablesWorld>(world: &mut W, actor: ActorIndex) {
    if place_panel(world, actor) {
        let marker = world
            .actors()
            .get(actor)
            .marker
            .expect("a roof panel has a marker");
        world.mark_marker_for_deletion(marker);
    }
}

/// A shot breaks the panel into more particles the bigger what hit it is: the argument is the
/// attacker's marker.
///
/// # Panics
///
/// \[G\] If the shot names no marker (the original reads through the null pointer): "the roof
/// panel is shot by no marker".
#[doc(alias = "func_80800414_chfactoryroofbits")]
pub fn panel_on_message<W: BreakablesWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    if message != Message::SHOT {
        return 0;
    }
    let attacker = word_marker(argument as u32).expect("the roof panel is shot by no marker");
    let position = world.actors().get(actor).position;
    let depth = local::<W, RoofPanel>(world, actor).extra_scale.z;
    let data = world.content().interactables.roof_breakables;
    if world.markers().get(attacker).has_actor() {
        let hit_by = world.actor_of_marker(attacker);
        if world.actors().get(hit_by).ids.actor_id() == BIG_BURST_ATTACKER {
            let emitter = world.add_emitter(BIG_BURST.0);
            world.run_particle_script(
                emitter,
                Some(&position),
                None,
                depth * BIG_BURST.1,
                data.panel_particles,
            );
            world.configure_emitter(
                emitter,
                EmitterSetting::VelocityBox(BIG_BURST_BOX.0, BIG_BURST_BOX.1),
            );
            world.spawn_particles(emitter, BIG_BURST.0);
        } else {
            small_burst(world, &position, depth, MEDIUM_BURST, data.panel_particles);
        }
    } else {
        small_burst(world, &position, depth, SMALL_BURST, data.panel_particles);
    }
    world.play_one_shot(actor, &position, data.panel_sound);
    let flag = panel_flag(world.actors().get(actor).ids.placement());
    world.set_progress_flag(flag);
    world.mark_for_deletion(actor);
    1
}

/// A burst of `count` particles at the panel, the script at `depth` times `scale`.
fn small_burst<W: BreakablesWorld>(
    world: &mut W,
    position: &Vec3,
    depth: f32,
    (count, scale): (i32, f32),
    particles: ParticleScriptRef,
) {
    let emitter = world.add_emitter(count);
    world.run_particle_script(emitter, Some(position), None, depth * scale, particles);
    world.spawn_particles(emitter, count);
}

/// The panel is drawn with the extra scale of its model.
#[doc(alias = "func_808005DC_chfactoryroofbits")]
pub fn panel_draw<W: BreakablesWorld>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    let scale = local::<W, RoofPanel>(world, actor).extra_scale;
    world.set_extra_scale(scale.x, scale.y, scale.z);
    world.draw_standard(actor, list);
}
