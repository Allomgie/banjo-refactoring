//! The boulders that only the Talon Torpedo smashes (`overlays/ch/talontorpedoboulder.c`, overlay
//! `chtalontorpedoboulder`): a hit explodes it with debris and a sound, sets the flag of its
//! variant (0x3EF plus the variant less 0x32), optionally shows a camera shot, and the boulder
//! is gone at load once its flag is set.

use super::breakables::{BreakablesWorld, destroyed_exploder};
use crate::interactables::kind_data;
use bt_game_core::actors::framework::KindEntry;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::draw::DrawHook;
use bt_game_core::actors::framework::kind::ActorInfo;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::world::{ParticleScriptRef, SoundScriptRef};
use bt_game_core::subsystems::camera::pod::PodFlags;
use bt_game_core::subsystems::effects::exploder::kind::ExploderOptions;
use bt_game_core::subsystems::progress::GameFlag;
use bt_render::gfx::display_list::DisplayList;
use bt_render::particles::manager::EmitterId;

/// The first variant of the boulders (their placement value); the variant less this indexes the
/// flags and the shot rows.
const FIRST_VARIANT: i32 = 0x32;

/// How many boulders have a flag.
const FLAG_COUNT: i32 = 5;

/// The first of the boulders' flags.
const FIRST_FLAG: i32 = 0x3EF;

/// What the original's search answers when no row matches (a row with this shot reads the same).
const NO_SHOT: i32 = -1;

/// The options of the explosion: rumble, shake, detach and remove the source.
const EXPLOSION: ExploderOptions = ExploderOptions(0xF);

/// The pod's options of the shot: freeze the player.
const SHOT_OPTIONS: PodFlags = PodFlags(0x10);

/// The part and the state of the model's part the draw selects.
const DRAWN_PART: (i32, i32) = (2, 1);

/// The sections of the exploded model the exploder's message shows and hides.
const SHOWN_SECTION: (i32, i32) = (1, 2);
const HIDDEN_SECTION: (i32, i32) = (2, 0);

/// A row of the table of camera shots: the boulder's variant less 0x32 and the node camera.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BoulderShotRow {
    /// The variant the row is for, less 0x32.
    pub variant: i16,
    /// The node camera of the shot.
    pub shot: i16,
}

/// The boulders' ROM content.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TalonTorpedoBoulderData {
    /// `D_80800240_chtalontorpedoboulder`: the particles of the debris.
    pub debris: ParticleScriptRef,
    /// `D_808002FC_chtalontorpedoboulder`: the sound.
    pub sound: SoundScriptRef,
    /// `D_80800314_chtalontorpedoboulder`: the rows of the shots.
    pub shots: Vec<BoulderShotRow>,
}

/// The boulder's entry for the registry.
pub fn entry<W: BreakablesWorld>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(365, 0x808002B4),
        info: info::<W>,
    }
}

/// The boulder's descriptor: the hooks of this module.
#[doc(alias = "chtalontorpedoboulder_entrypoint_0")]
pub fn info<W: BreakablesWorld>() -> ActorInfo<W> {
    let draw: DrawHook<W> = draw::<W>;
    ActorInfo {
        draw: Some(draw),
        first_update: Some(first_update::<W>),
        on_message: Some(on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The boulder's flag: 0x3EF plus its variant less 0x32; none for a variant outside the five.
#[doc(alias = "func_808001CC_chtalontorpedoboulder")]
pub fn boulder_flag<W: BreakablesWorld>(world: &W, actor: ActorIndex) -> Option<GameFlag> {
    let variant = world.actors().get(actor).behaviour.placement_value() as i32 - FIRST_VARIANT;
    (0..FLAG_COUNT)
        .contains(&variant)
        .then(|| GameFlag((variant + FIRST_FLAG) as u16))
}

/// The node camera of the boulder's shot: the row of its variant, if there is one. Only the
/// table's first row is looked at (the original's loop runs once).
#[doc(alias = "func_808001F8_chtalontorpedoboulder")]
pub fn camera_shot<W: BreakablesWorld>(world: &W, actor: ActorIndex) -> Option<i32> {
    let variant = world.actors().get(actor).behaviour.placement_value() as i32 - FIRST_VARIANT;
    let row = world
        .content()
        .interactables
        .talon_torpedo_boulder
        .shots
        .first()?;
    let shot = i32::from(row.shot);
    (i32::from(row.variant) == variant && shot != NO_SHOT).then_some(shot)
}

/// A boulder whose flag is set is removed at load; the others grow to twice their scale.
#[doc(alias = "func_8080000C_chtalontorpedoboulder")]
pub fn first_update<W: BreakablesWorld>(world: &mut W, actor: ActorIndex) {
    match boulder_flag(world, actor) {
        Some(flag) if world.progress_flag(flag) => world.mark_for_deletion(actor),
        _ => {
            let scale = world.actors().get(actor).scale;
            world.actors_mut().get_mut(actor).set_scale(scale + scale);
        }
    }
}

/// A hit smashes the boulder: explosion, debris, sound, flag and shot; the exploder's message
/// shows and hides the sections of the pieces.
#[doc(alias = "func_80800070_chtalontorpedoboulder")]
pub fn on_message<W: BreakablesWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    match message {
        Message::SHOT => {
            let flag = boulder_flag(world, actor);
            let shot = camera_shot(world, actor);
            let (position, scale, marker) = {
                let this = world.actors().get(actor);
                (this.position, this.scale, this.marker)
            };
            world.explode(actor, &position, EXPLOSION);
            let (debris, sound) = {
                let data = &world.content().interactables.talon_torpedo_boulder;
                (data.debris, data.sound)
            };
            world.run_particle_script(
                EmitterId::default(),
                Some(&position),
                Some(&position),
                scale,
                debris,
            );
            world.play_one_shot(actor, &position, sound);
            if let Some(flag) = flag {
                world.set_progress_flag(flag);
            }
            if let Some(shot) = shot {
                world.enter_pod_with_node_camera(marker, None, shot, SHOT_OPTIONS);
            }
        }
        Message::EXPLODED => {
            let exploder = destroyed_exploder(world);
            world.set_exploder_section(exploder, SHOWN_SECTION.0, SHOWN_SECTION.1);
            world.set_exploder_section(exploder, HIDDEN_SECTION.0, HIDDEN_SECTION.1);
        }
        _ => return 0,
    }
    1
}

/// Draws the boulder with its second part showing.
#[doc(alias = "func_80800194_chtalontorpedoboulder")]
pub fn draw<W: BreakablesWorld>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    world.set_part_selector(DRAWN_PART.0, DRAWN_PART.1);
    world.draw_standard(actor, list);
}
