//! The invisibility pot (`overlays/ch/transparencypot.c`, overlay `chtransparencypot`, 6 functions):
//! a pot that makes the player invisible. A touch sends the player the interrupt 0x67 with the pot's
//! yaw (the time), sparkles and plays a sound; the pot then hides and comes back after the yaw
//! times a random factor between a half and one.
//!
//! | Original | Rust |
//! |---|---|
//! | `chtransparencypot_entrypoint_0` | [`invisibility_pot_entry`], [`invisibility_pot_info`] |
//! | `func_8080000C_chtransparencypot` | [`first_update`] |
//! | `func_8080001C_chtransparencypot` | [`set_state`] |
//! | `func_808000B8_chtransparencypot` | [`update`] |
//! | `func_80800104_chtransparencypot` | [`on_message`] |
//! | `func_80800148_chtransparencypot` | [`touched`] |
//!
//! # Equivalence decisions
//!
//! - **The state** is the animation the pot plays (`VISIBLE`, `HIDDEN`); [`set_state`] starts the
//!   animation of any mode, as the original does, and treats the two it knows.
//! - **\[D\]** The original's `func_8010A570` call in the hiding branch has no argument (the actor stays
//!   in its register); the port passes the actor. The update's extra arguments are not used.
//! - **The kind's views.** The lifecycle word's bit 16 (`LifecycleFlags::visible`) is set while the pot
//!   is there.

use bt_game_core::actors::framework::KindEntry;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::deferred::word_marker;
use bt_game_core::actors::framework::kind::{ActorId, ActorInfo};
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::world::SoundScriptRef;
use bt_game_core::actors::player::{InterruptId, PlayerSlot};

use super::pickups::shared::{PickupKindsServices, kind_entry};

/// The actor id of the invisibility pot.
pub const INVISIBILITY_POT: ActorId = ActorId(0x2BB);

/// The overlay `chtransparencypot`'s place in the overlay table.
const OVERLAY: u16 = 558;

/// Where the descriptor lies (`D_808001B0_chtransparencypot`).
const DESCRIPTOR: u32 = 0x8080_01B0;

/// The modes of [`set_state`]: the pot appears, the pot hides.
pub const APPEARS: u32 = 1;
pub const HIDES: u32 = 2;

/// The animation state in which the pot waits for its time to run out.
const HIDDEN: u32 = 2;

/// The pot's scale.
const SCALE: f32 = 0.5;

/// The interrupt that makes the player invisible, and the pot's sparkle.
const INVISIBLE: InterruptId = InterruptId(0x67);
const TOUCH_SPARKLE: i32 = 2;

/// The factor of the yaw by which the pot stays away: its bounds.
const AWAY_LOW: f32 = 0.5;
const AWAY_HIGH: f32 = 1.0;

/// The invisibility pot's ROM content.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct InvisibilityPotData {
    /// The sound script played at a touch (`D_808001F8_chtransparencypot`).
    pub touch_sound: SoundScriptRef,
}

/// `func_8080000C_chtransparencypot`: the first update: the pot's scale.
#[doc(alias = "func_8080000C_chtransparencypot")]
pub fn first_update<W: PickupKindsServices>(world: &mut W, actor: ActorIndex) {
    world.actors_mut().get_mut(actor).set_scale(SCALE);
}

/// `func_8080001C_chtransparencypot`: mode 1 shows the pot (it is there and collidable, and fades in),
/// mode 2 hides it (not collidable, and its timer is its yaw times a random factor); the animation of
/// the mode starts in either case.
#[doc(alias = "func_8080001C_chtransparencypot")]
pub fn set_state<W: PickupKindsServices>(world: &mut W, actor: ActorIndex, mode: u32) {
    match mode {
        APPEARS => {
            let this = world.actors_mut().get_mut(actor);
            this.lifecycle.set_visible(true);
            world.set_collidable(actor, true);
            world.actors_mut().get_mut(actor).start_fade_in();
        }
        HIDES => {
            world
                .actors_mut()
                .get_mut(actor)
                .lifecycle
                .set_visible(false);
            world.set_collidable(actor, false);
            let factor = world.next_float_in(AWAY_LOW, AWAY_HIGH);
            let this = world.actors_mut().get_mut(actor);
            this.timer = this.rotation.y * factor;
        }
        _ => {}
    }
    world.start_state(actor, AnimationIndex(mode));
}

/// `func_808000B8_chtransparencypot`: the update of each frame: a hidden pot counts its time down and
/// shows itself when it runs out.
#[doc(alias = "func_808000B8_chtransparencypot")]
pub fn update<W: PickupKindsServices>(world: &mut W, actor: ActorIndex) {
    if world.actors().get(actor).territory.kind_state() != HIDDEN {
        return;
    }
    let mut timer = world.actors().get(actor).timer;
    let ran_out = world.step_timer(&mut timer);
    world.actors_mut().get_mut(actor).timer = timer;
    if ran_out {
        set_state(world, actor, APPEARS);
    }
}

/// `func_80800104_chtransparencypot`: the message hook: a touch is the pot's.
///
/// # Panics
///
/// On a touch by no marker (the original reads through a null pointer).
#[doc(alias = "func_80800104_chtransparencypot")]
pub fn on_message<W: PickupKindsServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    if message != Message::TOUCHED {
        return 0;
    }
    let toucher = word_marker(argument as u32).expect("invisibility pot: touched by no marker");
    let player = world.markers().get(toucher).player();
    touched(world, actor, player);
    1
}

/// `func_80800148_chtransparencypot`: the player touches the pot: the player is made invisible for the
/// pot's yaw seconds, the pot sparkles and sounds and hides.
#[doc(alias = "func_80800148_chtransparencypot")]
pub fn touched<W: PickupKindsServices>(world: &mut W, actor: ActorIndex, player: PlayerSlot) {
    let (yaw, position) = {
        let this = world.actors().get(actor);
        (this.rotation.y, this.position)
    };
    world.send_interrupt_with_value(player, INVISIBLE, yaw);
    world.sparkle(&position, TOUCH_SPARKLE);
    let sound = world.content().collectibles.invisibility_pot.touch_sound;
    world.play_sound_script(Some(&position), Some(sound));
    set_state(world, actor, HIDES);
}

/// The descriptor of the invisibility pot.
pub fn invisibility_pot_info<W: PickupKindsServices>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: INVISIBILITY_POT,
        first_update: Some(first_update::<W>),
        update: Some(update::<W>),
        on_message: Some(on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The entry of the invisibility pot (`chtransparencypot_entrypoint_0`).
#[doc(alias = "chtransparencypot_entrypoint_0")]
pub fn invisibility_pot_entry<W: PickupKindsServices>() -> KindEntry<W> {
    kind_entry(OVERLAY, DESCRIPTOR, invisibility_pot_info::<W>)
}
