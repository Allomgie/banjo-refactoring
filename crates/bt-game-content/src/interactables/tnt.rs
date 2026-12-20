//! The TNT of Glitter Gulch Mine (`overlays/ch/tnt/`): the detonator, which the Detonator
//! transformation sets off, and the targets that it blows up.
//!
//! - [`detonator`] (`ch/tnt/detonator.c`): the charge, its countdown and the link the targets
//!   make to it;
//! - [`targets`] (`ch/tnt/blockage.c`, `ch/tnt/hut.c`): the rubble blockage and the hut;
//! - the mine cell door (`ch/tnt/minecelldoor.c`) is [`tnt_demolition`](super::tnt_demolition)'s.
//!
//! The kinds reach the exploder through the breakables' library
//! ([`explode_ahead`](super::breakables::explode_ahead),
//! [`destroyed_exploder`](super::breakables::destroyed_exploder)) and its services; what is new
//! is [`TntServices`].
//!
//! - **\[D\] The services are one narrow trait.** [`TntServices`] adds, to the library's
//!   [`BreakServices`], one method per callee of the TNT kinds that leaves the content; the oracle
//!   replaces each by the stub of its original. A callee whose port item needs nothing but the
//!   framework (`send_message`, `target_nearest`, `Actor::set_active`, `MessageReplies::set_vector`,
//!   `PlayerSense::{transformation, position}`) is not a service: the kinds call it directly and
//!   the specifications let its original run.

use super::breakables::BreakServices;
use super::tnt_demolition::mine_cell_door;
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::KindEntry;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::ActorId;
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::world::{AssetRef, ParticleScriptRef, SoundScriptRef};
use bt_game_core::actors::player::{InterruptId, InterruptReply};
use bt_game_core::subsystems::camera::shakes::{ShakeAxis, ShakeRef};
use bt_game_core::subsystems::effects::exploder::kind::DustKind;
use bt_render::gfx::display_list::DisplayList;

pub mod detonator;
pub mod targets;

/// What the TNT kinds reach of the rest of the game besides the breakables' services: one method
/// per callee that leaves the content, with the original's name in its documentation.
pub trait TntServices: BreakServices {
    /// The time of the last frame in seconds (`func_800D8FF8`).
    fn frame_delta(&mut self) -> f32;

    /// Starts, keeps or stops the actor's loop sound at a position
    /// (`_subaddieaudioloop_entrypoint_4`).
    fn update_loop_sound(
        &mut self,
        actor: ActorIndex,
        position: &Vec3,
        enable: bool,
        sound: SoundScriptRef,
    );

    /// Whether the actor's animation has stopped (`func_80101DDC`).
    fn is_stopped(&mut self, actor: ActorIndex) -> bool;

    /// Starts the animation of a state and makes it the actor's state (`func_80102424`).
    fn play_animation(&mut self, actor: ActorIndex, index: AnimationIndex);

    /// Starts the animation of a state (`func_80101FDC`).
    fn start_animation(&mut self, actor: ActorIndex, index: AnimationIndex);

    /// Lets the actor be active everywhere, or only in the kind's radius
    /// (`_subaddieDll_entrypoint_4`).
    fn reset_activity_radius(&mut self, actor: ActorIndex, everywhere: bool);

    /// Sends the main player an interrupt from a marker (`func_800904F4`).
    fn send_main_player_interrupt_from(
        &mut self,
        interrupt: InterruptId,
        marker: Option<MarkerId>,
    ) -> InterruptReply;

    /// Starts a camera shake whose source is at a point (`func_800E1610`).
    fn start_shake_at(
        &mut self,
        axis: ShakeAxis,
        amplitude: f32,
        decay: f32,
        position: &Vec3,
    ) -> ShakeRef;

    /// Plays a positional sound, muffled underwater, unless the listener is `far` or more away
    /// (`func_800C4104`).
    fn play_positional_muffled_underwater(
        &mut self,
        sound: i32,
        pitch: f32,
        volume: i32,
        position: &Vec3,
        near: f32,
        far: f32,
    );

    /// Sets the dust of an impact of the pieces and its scale (`chexploder_entrypoint_15`).
    fn set_exploder_dust(&mut self, exploder: ActorIndex, kind: DustKind, scale: f32);

    /// Keeps the pieces of the listed bones moving and stops the others
    /// (`chexploder_entrypoint_10`).
    fn keep_exploder_bones(&mut self, exploder: ActorIndex, bones: &[i16]);

    /// The particle script of an explosion (`_fxgenlist_entrypoint_2`).
    fn explosion_script(&mut self) -> ParticleScriptRef;

    /// Where a bone of the pose being drawn is (`func_800DBEFC(func_80104130(), bone)`).
    fn bone_position(&mut self, bone: i32) -> Vec3;

    /// The asset of a sprite, loaded on a miss (`func_800D674C`).
    fn sprite_asset(&mut self, id: u16) -> Option<AssetRef>;

    /// Sets the sprite renderer's combine mode (`func_800E2588`).
    fn set_sprite_combine_mode(&mut self, mode: u32);

    /// Sets whether the renderer keeps small far sprites (`func_800E24D8`).
    fn set_keep_small(&mut self, keep: u32);

    /// Draws a billboard of a sprite (`func_800E2AA4`).
    fn draw_billboard(
        &mut self,
        list: &mut DisplayList,
        sprite: Option<AssetRef>,
        frame: u32,
        flip: bool,
        position: &Vec3,
        scale: &Vec3,
    );
}

/// The four kinds of the unit with the actor id each is registered under (the positions of their
/// getters in the original's table, `ge/markersDll.c`).
pub fn tnt_kinds<W: TntServices>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![
        (detonator::BLOCKAGE, targets::blockage_entry()),
        (detonator::DETONATOR, detonator::entry()),
        (detonator::HUT, targets::hut_entry()),
        (detonator::MINE_CELL_DOOR, mine_cell_door::entry()),
    ]
}
