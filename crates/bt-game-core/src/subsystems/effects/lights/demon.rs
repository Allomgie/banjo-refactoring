//! `subsystems::effects::lights::demon` (TU `ch/light/demon.c`, overlay `chlightdemon`; wave 4d, unit `l5/lights`, plan
//! `l5/lights.md` F1 to F6): the two light demon kinds, markers of the map. The first follows its path at a speed of 650 with a
//! point light that it makes when it is activated and moves to itself after the path step each frame; the second sends the main
//! player the interrupt 3 while a bit of the player's contact flags is set.
//!
//! | Original | Rust |
//! |---|---|
//! | `chlightdemon_entrypoint_0` | [`light_demon_entry`] |
//! | `func_8080000C_chlightdemon` | [`follow_path_with_light`] |
//! | `func_8080003C_chlightdemon` | [`light_demon_first_update`] |
//! | `func_80800060_chlightdemon` | [`light_demon_on_message`] |
//! | `func_808000D8_chlightdemon` | [`interrupt_player_on_state`] |
//! | `chlightdemon_entrypoint_1` | [`player_interrupt_entry`] |
//!
//! # Equivalence decisions
//!
//! - **\[D\] The descriptors.** The rest of each descriptor (the ids, the flags, the generic update, draw and spawn hooks
//!   `func_80102EC0`, `func_80101870`, `func_8010A730` and `func_80107C2C`) is initialised data of the build; the entries set only
//!   the hooks of this file.
//! - **\[D\] The services.** One method per original callee that the oracle replaces by a stub ([`LightDemonServices`]; the lights
//!   are [`LightServices`]). The light's radii and colour are ROM content: the world sets them from their symbols.
//! - **\[D\] The light's id** is kept in the first word of the actor's local block after the generic fields (+0x28), as the
//!   original stores it; the light is never freed (no hook of either kind frees it; nothing observable).
//! - **\[D\] The third argument** the original passes to `func_800C8CB8` in the path step (the actor) is not read by the callee.

use super::{LightServices, local_word, set_local_word};
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::kind::ActorInfo;
use crate::actors::framework::messages::Message;
use crate::actors::framework::world::ActorWorld;
use crate::actors::player::PlayerSlot;
use bt_render::lighting::light_list::LightId;

/// The path speed of the light demon.
pub const LIGHT_DEMON_PATH_SPEED: f32 = 650.0;
/// The bit of the player's contact flags that makes the second kind send its interrupt (`state << 4 < 0`).
const CONTACT_BIT: u32 = 1 << 27;
/// The kind of hit the second kind sends.
pub const DEMON_INTERRUPT: i32 = 3;
/// Where the light's id lies in the actor's local block (+0x28).
const LIGHT_AT: usize = 0x10;

/// What the light demons ask of the world beyond the lights, one method per original callee that the oracle replaces by a stub.
pub trait LightDemonServices {
    /// `func_80105834`: the actor's step along its path.
    fn follow_path(&mut self, actor: ActorIndex);
    /// `func_80105A9C`: sets the speed of the actor's path follower.
    fn set_path_speed(&mut self, actor: ActorIndex, speed: f32);
    /// `func_800C8D4C` with `D_80800194_chlightdemon` (ROM content, named by its symbol): sets the radii of the demon's light.
    fn set_demon_light_radii(&mut self, light: LightId);
    /// `func_800C8E84` with `D_80800188_chlightdemon` (ROM content, named by its symbol): colours the demon's light.
    fn set_demon_light_colour(&mut self, light: LightId);
    /// `func_800F54E4`: the main player.
    fn main_player(&mut self) -> PlayerSlot;
    /// `func_800F581C`: the surface flags of the player's contact (0 where it touches nothing).
    fn player_contact_flags(&mut self, player: PlayerSlot) -> i32;
    /// `func_800F796C`: hits the player with a kind of hit (side 1).
    fn hit_player(&mut self, player: PlayerSlot, kind: i32);
}

/// What the light demons need of the world.
pub trait LightDemonBounds: ActorWorld + LightServices + LightDemonServices {}

impl<W> LightDemonBounds for W where W: ActorWorld + LightServices + LightDemonServices {}

/// F1. The descriptor of the light demon that follows a path: its path step, first update and message hook.
#[doc(alias = "chlightdemon_entrypoint_0")]
pub fn light_demon_entry<W: LightDemonBounds>() -> ActorInfo<W> {
    ActorInfo {
        alternative_update: Some(follow_path_with_light::<W>),
        first_update: Some(light_demon_first_update::<W>),
        on_message: Some(light_demon_on_message::<W>),
        ..ActorInfo::default()
    }
}

/// F2. The path step, then the point light moves to the actor.
#[doc(alias = "func_8080000C_chlightdemon")]
pub fn follow_path_with_light<W: LightDemonBounds>(world: &mut W, actor: ActorIndex) {
    world.follow_path(actor);
    let this = world.actors().get(actor);
    let light = LightId(local_word(this, LIGHT_AT) as i32);
    let position = this.position;
    world.set_light_position(light, &position);
}

/// F3. The first update: the path speed is 650.
#[doc(alias = "func_8080003C_chlightdemon")]
pub fn light_demon_first_update<W: LightDemonBounds>(world: &mut W, actor: ActorIndex) {
    world.set_path_speed(actor, LIGHT_DEMON_PATH_SPEED);
}

/// F4. The message hook: the activation makes the point light (radii, position, colour) and keeps its id; every other message is
/// not answered (0).
#[doc(alias = "func_80800060_chlightdemon")]
pub fn light_demon_on_message<W: LightDemonBounds>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _data: i32,
) -> i32 {
    if message != Message::ACTIVATED {
        return 0;
    }
    let light = world.allocate_light();
    set_local_word(world.actors_mut().get_mut(actor), LIGHT_AT, light.0 as u32);
    world.set_demon_light_radii(light);
    let position = world.actors().get(actor).position;
    world.set_light_position(light, &position);
    world.set_demon_light_colour(light);
    1
}

/// F5. The update of the second kind: while bit 27 of the main player's contact flags is set, the player gets the interrupt 3.
#[doc(alias = "func_808000D8_chlightdemon")]
pub fn interrupt_player_on_state<W: LightDemonBounds>(world: &mut W, _actor: ActorIndex) {
    let player = world.main_player();
    let flags = world.player_contact_flags(player);
    if flags as u32 & CONTACT_BIT != 0 {
        world.hit_player(player, DEMON_INTERRUPT);
    }
}

/// F6. The descriptor of the light demon that interrupts the player: its update.
#[doc(alias = "chlightdemon_entrypoint_1")]
pub fn player_interrupt_entry<W: LightDemonBounds>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(interrupt_player_on_state::<W>),
        ..ActorInfo::default()
    }
}
