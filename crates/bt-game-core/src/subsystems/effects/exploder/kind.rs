//! `subsystems::effects::exploder::kind` (`overlays/ch/exploder.c`, overlay `chexploder`; plan
//! `4d/l5/exploders.md`, F1 to F4 and F24, types T1 to T3): the exploder's types, its descriptor and
//! its small hooks. The pieces' physics and creation are [`pieces`](super::pieces), the starts and the
//! tuning entry points [`api`](super::api).
//!
//! | Original | Item |
//! |---|---|
//! | `chexploder_entrypoint_0`, `D_80801AE0_chexploder` | [`exploder_entry`] |
//! | `func_8080000C_chexploder` | [`exploder_first_update`] |
//! | `func_80800014_chexploder` | [`exploder_update`] |
//! | `func_80800078_chexploder`, `func_80800034_chskeletonexplode` | [`release_model_instance`] (merged: the two bodies are identical) |
//! | `func_808000C0_chexploder` | [`exploder_on_message`] |
//!
//! - **\[D\]** The descriptor's data (the ids' model and flags, the generic hooks `func_80102EC0`,
//!   `func_801018A4` and `func_80107C2C`) is initialised data of the build (`bt_game`'s registration);
//!   [`exploder_entry`] sets the actor id, the update, the removal, the first update and the message
//!   hook.
//! - **\[D\]** The head's options are a halfword in the original (`(s16) options`); the head keeps
//!   them as the unsigned halfword's value.

use super::ExploderBounds;
use super::pieces::pose_exploder;
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::kind::{ActorId, ActorInfo};
use crate::actors::framework::messages::Message;
use bt_core::math::vec3::Vec3;

/// The exploder's actor id.
pub const EXPLODER: ActorId = ActorId(0x1FF);

/// The state in which the pieces fly.
const STATE_FLYING: i32 = 1;
/// The state of an exploder that has nothing left to move.
const STATE_DONE: i32 = 2;
/// The draw layer the finished exploder goes to.
const DONE_DRAW_LAYER: i32 = 2;

/// T3. The exploder's options (open set).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ExploderOptions(pub i32);

impl ExploderOptions {
    /// Rumbles the controller.
    pub const RUMBLE: ExploderOptions = ExploderOptions(1);
    /// Shakes the camera.
    pub const SHAKE: ExploderOptions = ExploderOptions(2);
    /// Detaches the source (it becomes uncollidable).
    pub const DETACH_SOURCE: ExploderOptions = ExploderOptions(4);
    /// Removes the source.
    pub const REMOVE_SOURCE: ExploderOptions = ExploderOptions(8);
    /// The pieces do not collide with the map.
    pub const NO_COLLIDE: ExploderOptions = ExploderOptions(0x10);
    /// Bone 3's piece is thrown too.
    pub const KEEP_BONE_3: ExploderOptions = ExploderOptions(0x20);
    /// Clears bit 16 of the source's lifecycle word.
    pub const CLEAR_SOURCE_BIT: ExploderOptions = ExploderOptions(0x40);
    /// Makes the pieces from the source's animated pose.
    pub const FROM_POSE: ExploderOptions = ExploderOptions(0x80);
    /// Plays only one impact sound.
    pub const ONE_IMPACT_SOUND: ExploderOptions = ExploderOptions(0x100);

    /// Whether every bit of `flag` is set.
    pub fn has(self, flag: ExploderOptions) -> bool {
        self.0 & flag.0 != 0
    }
}

/// T3. The dust of an impact.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DustKind(pub u8);

impl DustKind {
    /// No dust.
    pub const NONE: DustKind = DustKind(0);
}

/// The number of bytes the head holds for the sections' shown states (+0x19 to +0x53).
pub const SECTION_BYTES: usize = 59;

/// T1. The exploder's sections: the count (+0x18) and the shown byte of each section after it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExploderSections {
    /// The number of sections that are set (+0x18).
    pub count: u8,
    /// The shown state of section 1 to 59 (+0x19 to +0x53).
    pub shown: Vec<u8>,
}

impl Default for ExploderSections {
    fn default() -> Self {
        ExploderSections {
            count: 0,
            shown: vec![0; SECTION_BYTES],
        }
    }
}

/// A row of the impact sound table `D_80801B28_chexploder` (five halfwords; ROM content, read by
/// the world).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ImpactSound {
    /// The sound (+0x0).
    pub sound: i16,
    /// The volume (+0x2).
    pub volume: i16,
    /// The lowest pitch, in 1/256 (+0x4).
    pub pitch_min: i16,
    /// The highest pitch, in 1/256 (+0x6).
    pub pitch_max: i16,
    /// How much the pitch falls with each bounce, in 1/256 (+0x8).
    pub pitch_step: i16,
}

/// T1. The exploder's data block 0 (0x60 bytes).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExploderHead {
    /// The range of the speed a piece is thrown with (+0x0, +0x2).
    pub speed_range: [i16; 2],
    /// The range of the spins (+0x4, +0x6).
    pub spin_range: [i16; 2],
    /// The range of the gravity (+0x8, +0xA).
    pub gravity_range: [i16; 2],
    /// The radius of the sphere a piece collides with (+0xC).
    pub radius: i16,
    /// How often a piece may bounce (+0x10).
    pub max_bounces: i16,
    /// The impact sound, 1-based, 0 for none (+0x12): stored as it comes.
    pub impact_sound: u8,
    /// The dust of an impact (+0x13).
    pub dust_kind: DustKind,
    /// The model and the animation asset the exploder shows (+0x14, +0x16).
    pub models: [u16; 2],
    /// The sections (+0x18 to +0x53).
    pub sections: ExploderSections,
    /// The options (+0x54, a halfword).
    pub options: ExploderOptions,
    /// Whether the impact sound has played already (+0x56).
    pub muted: bool,
    /// The scale of the dust (+0x58).
    pub dust_scale: f32,
    /// The time since the last impact sound (+0x5C).
    pub sound_timer: f32,
}

impl ExploderHead {
    /// The row of the impact sound table the head's sound names: `None` for 0 (no sound).
    pub fn impact_row(&self) -> Option<usize> {
        usize::from(self.impact_sound).checked_sub(1)
    }
}

/// T2. One piece (0x3C bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ExploderPiece {
    /// Where the piece is, relative to its rest point (+0x00).
    pub position: Vec3,
    /// The bone's rest point (+0x0C).
    pub rest: Vec3,
    /// The velocity (+0x18).
    pub velocity: Vec3,
    /// The rotation in degrees (+0x24).
    pub rotation: Vec3,
    /// The spin about x and z (+0x30, +0x32).
    pub spin: [i16; 2],
    /// The gravity (+0x34).
    pub gravity: i16,
    /// Whether the piece does not collide with the map (+0x36 bit 15).
    pub no_collide: bool,
    /// Whether the piece moves (+0x36 bit 14).
    pub active: bool,
    /// Whether the next hit bounces the piece (+0x36 bit 13).
    pub can_bounce: bool,
    /// How often the piece has bounced (+0x38).
    pub bounces: u8,
    /// The piece's bone id (+0x39).
    pub bone: u8,
}

/// T2. Data block 1: one piece per bone.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExploderPieces(pub Vec<ExploderPiece>);

/// F1. The exploder's descriptor (`chexploder_entrypoint_0`, `D_80801AE0_chexploder`): its id and its
/// hooks. The rest of the descriptor is initialised data of the build.
#[doc(alias = "chexploder_entrypoint_0")]
pub fn exploder_entry<W: ExploderBounds>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: EXPLODER,
        update: Some(exploder_update::<W>),
        on_remove: Some(release_model_instance::<W>),
        first_update: Some(exploder_first_update::<W>),
        on_message: Some(exploder_on_message::<W>),
        ..ActorInfo::default()
    }
}

/// F2. The exploder's first update: nothing.
#[doc(alias = "func_8080000C_chexploder")]
pub fn exploder_first_update<W: ExploderBounds>(_world: &mut W, _actor: ActorIndex) {}

/// F3. The exploder's update: while it flies (state 1) the pieces move; when none is left it goes to
/// state 2, starts to fade out and moves to its draw layer.
#[doc(alias = "func_80800014_chexploder")]
pub fn exploder_update<W: ExploderBounds>(world: &mut W, actor: ActorIndex) {
    let state = world.actors().get(actor).territory.kind_state() as i32;
    if state == STATE_FLYING && super::pieces::move_pieces(world, actor) == 0 {
        world.start_state(actor, STATE_DONE);
        world.fade_out(actor);
        world.set_draw_layer(actor, DONE_DRAW_LAYER);
    }
}

/// F24. The removal of both kinds (`func_80800078_chexploder`, `func_80800034_chskeletonexplode`):
/// frees the marker's model instance, if it has one, and forgets it.
#[doc(alias = "func_80800078_chexploder")]
#[doc(alias = "func_80800034_chskeletonexplode")]
pub fn release_model_instance<W: ExploderBounds>(world: &mut W, actor: ActorIndex) {
    let Some(marker) = world.actors().get(actor).marker else {
        return;
    };
    if let Some(instance) = world.markers().get(marker).bone_matrices {
        world.free_model_instance(instance);
        world.markers_mut().get_mut(marker).bone_matrices = None;
    }
}

/// F4. The exploder's message hook: the draw message draws the model with the frame's list; the
/// pre-draw message poses the bones from the pieces; the activation message sets the models again;
/// every other message is not answered. The answer is 1 for the three and 0 otherwise.
#[doc(alias = "func_808000C0_chexploder")]
pub fn exploder_on_message<W: ExploderBounds>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    data: i32,
) -> i32 {
    match message {
        Message::DRAW_NOW => world.draw_with_message_list(actor),
        Message::PRE_DRAW => pose_exploder(world, actor, data),
        Message::ACTIVATED => {
            let models = world.exploder_head(actor).models;
            world.set_models(actor, models[0], models[1]);
        }
        _ => return 0,
    }
    1
}

/// The exploder's local block (+0x18): the centre the pieces fly away from.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ExploderLocal {
    /// Words 0 to 2.
    pub centre: Vec3,
}

impl ExploderLocal {
    /// The block as the actor's local bytes hold it.
    pub fn read(actor: &crate::actors::framework::array::Actor) -> ExploderLocal {
        let word = |n: usize| {
            f32::from_be_bytes(
                actor.local_raw()[4 * n..4 * n + 4]
                    .try_into()
                    .expect("four bytes"),
            )
        };
        ExploderLocal {
            centre: Vec3::new(word(0), word(1), word(2)),
        }
    }

    /// Stores the block into the actor's local bytes.
    pub fn write(&self, actor: &mut crate::actors::framework::array::Actor) {
        let words = [self.centre.x, self.centre.y, self.centre.z];
        for (n, word) in words.into_iter().enumerate() {
            actor.local_raw_mut()[4 * n..4 * n + 4].copy_from_slice(&word.to_be_bytes());
        }
    }
}
