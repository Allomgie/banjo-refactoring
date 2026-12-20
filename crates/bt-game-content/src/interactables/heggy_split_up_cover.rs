//! The cover of the split up pad in Heggy's house (`overlays/ch/heggy.c`, overlay `chheggy`, the
//! second of its two kinds; the first is the character, `actors::npc::heggy`). A shot or a drill
//! breaks it; its skeleton bursts into dust.
//!
//! | Original | Rust |
//! |---|---|
//! | `chheggy_entrypoint_1` | [`info`] |
//! | `func_808019CC_chheggy` | [`update`] |
//! | `func_80801A00_chheggy` | [`on_message`] |

use super::bill_drill_boulder::BillDrillServices;
use super::dirt_pile::{SkeletonDust, skeleton_dust};
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindEntry};
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::markers::{clear_prop_flag, set_collidable};
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::subsystems::progress::GameFlag;

/// The actor id of the cover.
pub const SPLIT_UP_COVER: ActorId = ActorId(0x52A);
/// The flag that remembers the cover is broken.
pub const BROKEN: GameFlag = GameFlag(0x581);
/// How much a drilled cover shakes.
const SHAKE: i32 = 11;
/// The animation a struck cover starts.
const STRUCK_ANIMATION: AnimationIndex = AnimationIndex(2);
/// The sections of the exploded model the exploder's message shows and hides.
const SHOWN_SECTION: (i32, i32) = (1, 0);
const HIDDEN_SECTION: (i32, i32) = (2, 1);
/// The parts of the model the draw selects.
const FIRST_PART: (i32, i32) = (1, 1);
const SECOND_PART: (i32, i32) = (2, 0);

/// The cover's ROM content.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SplitUpCoverData {
    /// `D_80801EE4_chheggy` and `D_80801F1C_chheggy`: the dust.
    pub dust: SkeletonDust,
}

/// The cover's entry for the registry.
pub fn entry<W: BillDrillServices>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(622, 0x80801F58),
        info: info::<W>,
    }
}

/// The cover's descriptor: the hooks of this module.
#[doc(alias = "chheggy_entrypoint_1")]
pub fn info<W: BillDrillServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W> as ActorHook<W>),
        on_message: Some(on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// A drilled cover shakes; when the drill leaves it, it breaks.
#[doc(alias = "func_808019CC_chheggy")]
pub fn update<W: BillDrillServices>(world: &mut W, actor: ActorIndex) {
    if world.shake_if_drilled(actor, SHAKE) {
        world.defer_message(actor, 1);
    }
}

/// The cover's messages: a shot starts it, the end of the loop explodes it, the skeleton's
/// explosion leaves dust and sections, and the pre-draw selects its parts.
#[doc(alias = "func_80801A00_chheggy")]
pub fn on_message<W: BillDrillServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::SHOT => {
            world.actors_mut().get_mut(actor).set_active(true);
            // The answer is not used (the original calls it for what it does).
            world.is_drilled_by(
                actor,
                bt_game_core::actors::framework::markers::MarkerId(argument as u8),
            );
            world.start_animation(actor, STRUCK_ANIMATION);
        }
        Message::AFTER_LOOP => {
            world.set_progress_flag(BROKEN);
            let position = world.actors().get(actor).position;
            world.explode_skeleton_at(actor, &position);
            set_collidable(world, actor, false);
            clear_prop_flag(world, actor);
        }
        Message::SKELETON_EXPLODED => {
            let exploder = world.exploder_of_message();
            let position = world.actors().get(actor).position;
            let dust = world.content().interactables.heggy_split_up_cover.dust;
            skeleton_dust(world, &position, dust);
            world.set_skeleton_section(exploder, SHOWN_SECTION.0, SHOWN_SECTION.1);
            world.set_skeleton_section(exploder, HIDDEN_SECTION.0, HIDDEN_SECTION.1);
            let marker = world.actors().get(actor).marker;
            world.mark_marker_for_deletion(marker.expect("the cover has a marker"));
        }
        Message::PRE_DRAW => {
            world.standard_pre_draw(actor);
            world.set_part_selector(FIRST_PART.0, FIRST_PART.1);
            world.set_part_selector(SECOND_PART.0, SECOND_PART.1);
        }
        _ => return 0,
    }
    1
}
