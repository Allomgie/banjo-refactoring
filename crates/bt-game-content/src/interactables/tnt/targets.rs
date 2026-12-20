//! The things the detonator blows up: the rubble blockage (`overlays/ch/tnt/blockage.c`, overlay
//! `chtntblockage`, 6 functions) and the hut (`overlays/ch/tnt/hut.c`, overlay `chtnthut`,
//! 5 functions). The mine cell door is [`mine_cell_door`](crate::interactables::tnt_demolition::mine_cell_door).
//!
//! A target sets off the exploder when the detonator tells it so (`TARGET_DETONATE`), tunes the
//! exploder and sets its flag when the exploder answers (`EXPLODED`), and finishes with a sound half
//! a second after its animation has started ([`fuse_burnt`]). When it is activated it links the
//! nearest detonator ([`link_target`]).
//!
//! | Original | Rust |
//! |---|---|
//! | `chtntblockage_entrypoint_0` | [`blockage_info`] |
//! | `func_8080000C_chtntblockage` | [`blockage_update`] |
//! | `func_80800088_chtntblockage` | [`blockage_first_update`] |
//! | `func_808000A8_chtntblockage` | [`blockage_flag`] |
//! | `func_808000B8_chtntblockage` | [`blockage_on_message`] |
//! | `func_80800184_chtntblockage` | [`blockage_blown_up`] |
//! | `chtnthut_entrypoint_0` | [`hut_info`] |
//! | `func_8080000C_chtnthut` | none: it does nothing, the descriptor has no first update |
//! | `func_80800014_chtnthut` | [`hut_update`] |
//! | `func_808000B0_chtnthut` | [`hut_on_message`] |
//! | `func_80800170_chtnthut` | [`hut_blown_up`] |
//!
//! The three targets (with the cell door) are no one kind with a parameter row: their `EXPLODED`
//! statements differ in setters, in order and in where the flag is set.

use super::TntServices;
use super::detonator::link_target;
use crate::interactables::breakables::{destroyed_exploder, explode_ahead};
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindEntry};
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorHook, MessageHook};
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::world::{ParticleScriptRef, SoundScriptRef};
use bt_game_core::subsystems::effects::exploder::kind::{DustKind, ExploderLocal, ExploderOptions};
use bt_game_core::subsystems::progress::GameFlag;
use bt_render::particles::manager::EmitterId;

/// The flag of the hut once it is blown up.
pub const HUT_BLOWN_UP: GameFlag = GameFlag(0x84);

/// The blockage's flag is its placement value plus this.
const BLOCKAGE_FLAG_BASE: u32 = 0x4C;

/// The seconds a target waits, after its animation has started, before it ends.
const FUSE_SECONDS: f32 = 0.5;
/// The state a target is in while it counts down.
const COUNTING_DOWN: u32 = 2;
/// The animation a target starts when it is blown up.
const BLOWN_UP_ANIMATION: AnimationIndex = AnimationIndex(2);

/// Where the explosion starts: how far in front of the target (negative: behind it) and how far
/// above it.
const BLOCKAGE_EXPLOSION: (f32, f32) = (-300.0, -110.0);
const HUT_EXPLOSION: (f32, f32) = (-100.0, 75.0);
/// The options of the explosion: none.
const EXPLOSION: ExploderOptions = ExploderOptions(0);

/// What the blockage's exploder is tuned to: the pieces' radius, the range of their speed, the
/// impact sound and the dust.
const BLOCKAGE_RADIUS: i32 = 50;
const BLOCKAGE_SPEED: (f32, f32) = (1200.0, 1400.0);
const BLOCKAGE_DUST: (DustKind, f32) = (DustKind(1), 1.2);
/// The hut's exploder: the pieces' radius.
const HUT_RADIUS: i32 = 60;
/// The impact sound of both.
const IMPACT_SOUND: i32 = 4;

/// The hut's end sound: sound, pitch, volume and the distances of full volume and silence.
const HUT_SOUND: (i32, f32, i32, f32, f32) = (0x43F, 0.9, 28000, 1250.0, 2500.0);

/// The targets' ROM content.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TntTargetsData {
    /// `D_80800288_chtntblockage`: the blockage's end sound.
    pub blockage_sound: SoundScriptRef,
    /// `D_8080029C_chtntblockage`: the particles of the blockage's debris.
    pub blockage_debris: ParticleScriptRef,
    /// `D_80800268_chtnthut`: the particles of the hut's debris.
    pub hut_debris: ParticleScriptRef,
    /// `D_808002D8_chtnthut`: the bones whose pieces keep moving (the list without its end).
    pub hut_bones: Vec<i16>,
}

/// The blockage's entry for the registry.
pub fn blockage_entry<W: TntServices>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(230, 0x80800240),
        info: blockage_info::<W>,
    }
}

/// The blockage's descriptor: the hooks of this module.
#[doc(alias = "chtntblockage_entrypoint_0")]
pub fn blockage_info<W: TntServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(blockage_update::<W> as ActorHook<W>),
        first_update: Some(blockage_first_update::<W> as ActorHook<W>),
        on_message: Some(blockage_on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The hut's entry for the registry.
pub fn hut_entry<W: TntServices>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(232, 0x80800220),
        info: hut_info::<W>,
    }
}

/// The hut's descriptor: the hooks of this module.
#[doc(alias = "chtnthut_entrypoint_0")]
pub fn hut_info<W: TntServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(hut_update::<W> as ActorHook<W>),
        on_message: Some(hut_on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// Counts the fuse of a target that is in its countdown: true once more than half a second has
/// passed (the original's two targets repeat these statements).
pub fn fuse_burnt<W: TntServices>(world: &mut W, actor: ActorIndex) -> bool {
    if world.actors().get(actor).territory.kind_state() != COUNTING_DOWN {
        return false;
    }
    let delta = world.frame_delta();
    let this = world.actors_mut().get_mut(actor);
    this.timer += delta;
    FUSE_SECONDS < this.timer
}

/// The blockage's countdown: when it has burnt, its sound plays and it is gone.
#[doc(alias = "func_8080000C_chtntblockage")]
pub fn blockage_update<W: TntServices>(world: &mut W, actor: ActorIndex) {
    if fuse_burnt(world, actor) {
        let position = world.actors().get(actor).position;
        let sound = world.content().interactables.tnt_targets.blockage_sound;
        world.play_sound_script(&position, sound);
        world.mark_for_deletion(actor);
    }
}

/// The blockage is lit by the map.
#[doc(alias = "func_80800088_chtntblockage")]
pub fn blockage_first_update<W: TntServices>(world: &mut W, actor: ActorIndex) {
    world.set_tint_from_ambient(actor);
}

/// The blockage's flag: its placement value plus 0x4C.
#[doc(alias = "func_808000A8_chtntblockage")]
pub fn blockage_flag<W: TntServices>(world: &W, actor: ActorIndex) -> GameFlag {
    let variant = world.actors().get(actor).behaviour.placement_value();
    GameFlag((variant + BLOCKAGE_FLAG_BASE) as u16)
}

/// The blockage's messages: the detonator's makes it explode, the exploder's tunes the pieces,
/// and its activation links the nearest detonator.
#[doc(alias = "func_808000B8_chtntblockage")]
pub fn blockage_on_message<W: TntServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    match message {
        Message::TARGET_DETONATE => {
            explode_ahead(
                world,
                actor,
                BLOCKAGE_EXPLOSION.0,
                Some(BLOCKAGE_EXPLOSION.1),
                EXPLOSION,
            );
        }
        Message::EXPLODED => blockage_blown_up(world, actor),
        Message::ACTIVATED => {
            let flag = blockage_flag(world, actor);
            link_target(world, actor, flag);
        }
        _ => return 0,
    }
    1
}

/// The exploder of the blockage is tuned, its debris bursts, and the flag is set; the blockage
/// starts its countdown.
#[doc(alias = "func_80800184_chtntblockage")]
pub fn blockage_blown_up<W: TntServices>(world: &mut W, actor: ActorIndex) {
    let exploder = destroyed_exploder(world);
    world.set_exploder_radius(exploder, BLOCKAGE_RADIUS);
    world.set_exploder_speed(exploder, BLOCKAGE_SPEED.0, BLOCKAGE_SPEED.1);
    world.set_exploder_impact_sound(exploder, IMPACT_SOUND);
    world.set_exploder_dust(exploder, BLOCKAGE_DUST.0, BLOCKAGE_DUST.1);
    let debris = world.content().interactables.tnt_targets.blockage_debris;
    burst_debris(world, actor, exploder, debris);
    let flag = blockage_flag(world, actor);
    world.set_progress_flag(flag);
    world.start_animation(actor, BLOWN_UP_ANIMATION);
    world.actors_mut().get_mut(actor).set_active(true);
}

/// Runs the debris of a target at its position, away from the exploder's centre.
fn burst_debris<W: TntServices>(
    world: &mut W,
    actor: ActorIndex,
    exploder: ActorIndex,
    debris: ParticleScriptRef,
) {
    let (position, scale) = {
        let this = world.actors().get(actor);
        (this.position, this.scale)
    };
    let centre = ExploderLocal::read(world.actors().get(exploder)).centre;
    world.run_particle_script(
        EmitterId::default(),
        Some(&position),
        Some(&centre),
        scale,
        debris,
    );
}

/// The hut's empty first update: the original does nothing (`func_8080000C`), so the descriptor has no
/// hook for it.
#[doc(alias = "func_8080000C_chtnthut")]
pub fn hut_first_update_nothing() {}

/// The hut's countdown: when it has burnt, its sound plays and it is gone.
#[doc(alias = "func_80800014_chtnthut")]
pub fn hut_update<W: TntServices>(world: &mut W, actor: ActorIndex) {
    if fuse_burnt(world, actor) {
        let position = world.actors().get(actor).position;
        let (sound, pitch, volume, near, far) = HUT_SOUND;
        world.play_positional_muffled_underwater(sound, pitch, volume, &position, near, far);
        world.mark_for_deletion(actor);
    }
}

/// The hut's messages: the detonator's makes it explode, the exploder's tunes the pieces, and its
/// activation links the nearest detonator.
#[doc(alias = "func_808000B0_chtnthut")]
pub fn hut_on_message<W: TntServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    match message {
        Message::TARGET_DETONATE => {
            explode_ahead(
                world,
                actor,
                HUT_EXPLOSION.0,
                Some(HUT_EXPLOSION.1),
                EXPLOSION,
            );
        }
        Message::EXPLODED => hut_blown_up(world, actor),
        Message::ACTIVATED => {
            link_target(world, actor, HUT_BLOWN_UP);
        }
        _ => return 0,
    }
    1
}

/// The exploder of the hut is tuned, its debris bursts, the hut starts its countdown, and the flag
/// is set.
#[doc(alias = "func_80800170_chtnthut")]
pub fn hut_blown_up<W: TntServices>(world: &mut W, actor: ActorIndex) {
    let exploder = destroyed_exploder(world);
    world.set_exploder_radius(exploder, HUT_RADIUS);
    world.set_exploder_impact_sound(exploder, IMPACT_SOUND);
    let bones = world.content().interactables.tnt_targets.hut_bones.clone();
    world.keep_exploder_bones(exploder, &bones);
    let debris = world.content().interactables.tnt_targets.hut_debris;
    burst_debris(world, actor, exploder, debris);
    world.start_animation(actor, BLOWN_UP_ANIMATION);
    world.actors_mut().get_mut(actor).set_active(true);
    world.set_progress_flag(HUT_BLOWN_UP);
}
