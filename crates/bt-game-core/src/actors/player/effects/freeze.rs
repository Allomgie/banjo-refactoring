//! The freeze effect (`overlays/ch/1pfreeze.c`, actor 0x2C5; plan `4c/g5/effect_actors.md`, F7
//! and F8).
//!
//! The block of ice around a frozen player in the multiplayer first-person game: it grows,
//! holds, shatters and is removed. The other panes draw it in three passes (the player's three
//! hit spheres); the frozen player's own pane gets a screen tint instead.
//!
//! - **\[E\]** The actor's data block 0 (`func_80100094`) is the typed view [`FreezeData`] behind
//!   [`FreezeView`] (the plan's idiom: reached through the accessor each time, never held across a
//!   world call). The tint is three integers (`func_800EFA88` stores
//!   `s32`s and `func_800B99CC` takes `[i32; 3]`; the plan's `[f32; 3]` and the decomp's `f32 tint[3]`
//!   are wrong).
//! - **\[E\]** The framework calls of the freeze and the feathers are [`EffectActorWorld`]'s
//!   methods (plan §0.3), the player's by-slot queries and the renderer's are [`FreezeServices`]
//!   (narrow traits, D-4b-5; each method names its original and the owner of the item the world
//!   forwards it to). The actor's state is the six bits of the territory word
//!   ([`TerritoryFlags::kind_state`](crate::actors::framework::flags::TerritoryFlags::kind_state)); `func_80101FDC` stores it through the kind's table, so the
//!   hooks read it from the record and [`EffectActorWorld::start_state`] sets it.
//! - **\[A\]** The shatter (`_sufreezy_entrypoint_4`, 4d's `su/freezy`) is not ported:
//!   [`FreezeServices::shatter`].
//! - **\[C\]** The fade divides by the duration. A duration of 0 with a timer of 0 is 0/0: the
//!   console traps after the timer's store, Rust gives NaN (category A, `PORTING_GUIDE` §6.1). No
//!   writer stores a duration of 0 ([`enter_state`] stores 0.25), so the specification's domain
//!   excludes it; a unit test shows the NaN path.
//! - **\[D\]** The hooks are `pub` (the oracle's adapters reach them). `first_update`
//!   (`func_8080000C_ch1pfreeze`) is empty.

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::draw::DrawHook;
use crate::actors::framework::kind::{ActorId, ActorInfo};
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::messages::Message;
use crate::actors::framework::world::{ActorWorld, EngineWorld};
use crate::actors::player::PlayerSlot;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::lerp;
use bt_core::math::vec3::Vec3;
use bt_core::time::countdown_step;
use bt_render::gfx::display_list::DisplayList;

/// T3. The freeze actor's data block 0 (`FreezeData`, 0x20 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FreezeData {
    /// The frozen player's slot (+0x00).
    pub player: u32,
    /// The screen tint's colour (+0x04; three integers).
    pub tint: [i32; 3],
    /// The screen tint's alpha (+0x10).
    pub alpha: i32,
    /// The time left in the state (+0x14).
    pub timer: f32,
    /// The state's length (+0x18).
    pub duration: f32,
    /// How much of the ice is there, 0 to 1 (+0x1C).
    pub fade: f32,
}

/// T4. The freeze's states, the kind's state number \[O2\].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FreezeState(pub i32);

impl FreezeState {
    /// The ice grows.
    pub const GROWING: Self = Self(2);
    /// The ice holds.
    pub const HOLDING: Self = Self(3);
    /// The ice shatters and fades.
    pub const SHATTERING: Self = Self(4);
}

/// The id of the freeze actor.
pub const FREEZE_ACTOR: ActorId = ActorId(0x2C5);

/// The interrupt the frozen player gets when the ice is removed early.
const UNFROZEN_INTERRUPT: i32 = 0xF;

/// The pieces the shatter breaks into (`_sufreezy_entrypoint_4`'s second argument).
const SHATTER_PIECES: i32 = 8;

/// The time of a growing and of a shattering ice, in seconds.
const STATE_TIME: f32 = 0.25;

/// The tint of the frozen player's pane.
const TINT: [i32; 3] = [0x80, 0xC0, 0xFF];

/// The size the ice is drawn at when its pass's sphere has radius 75.
const ICE_UNIT: f32 = 75.0;

/// The world's typed view of the freeze actor's data.
pub trait FreezeView {
    /// The actor's data block 0 (`func_80100094`, `Actors::local_data`).
    fn freeze_data(&self, actor: ActorIndex) -> &FreezeData;
    /// The actor's data block 0, to change.
    fn freeze_data_mut(&mut self, actor: ActorIndex) -> &mut FreezeData;
}

/// What the freeze and the feathers ask of the actor framework, one method per original callee
/// (plan §0.3; D-4b-5; the owner is `actors::framework`).
pub trait EffectActorWorld: ActorWorld {
    /// `func_80108474` (`spawn::spawn_at_point`). Spawns an actor at a point (truncated) with a yaw;
    /// `None` where the spawn fails (the original reads through NULL then).
    fn spawn_actor(&mut self, actor_id: ActorId, position: &Vec3, yaw: i32) -> Option<ActorIndex>;
    /// `func_80101FDC` (`animation::playback::start_animation`). Starts the kind's table entry of
    /// the state number and stores the number as the actor's state.
    fn start_state(&mut self, actor: ActorIndex, state: i32);
    /// `func_80101870` (`model_draw::set_standard_draw`). Draws the actor's model into the list.
    fn draw_actor_model(&mut self, actor: ActorIndex, list: &mut DisplayList);
    /// `_subaddiefade_entrypoint_1` (wave 5's `su/baddiefade`). Sets the actor's fade alpha.
    fn fade_actor(&mut self, actor: ActorIndex, alpha: i32);
}

/// What the freeze asks of the rest of the game, one method per original callee (D-4b-5).
pub trait FreezeServices {
    /// `func_800F7B9C` (`StateMachineWorld::send_interrupt`). Sends an interrupt to the player.
    fn send_interrupt(&mut self, player: PlayerSlot, interrupt: i32);
    /// `func_800A89F8` (`bt_render::gfx::split_screen::SplitScreen::current`). The pane that is
    /// drawn now.
    fn current_pane(&mut self) -> i32;
    /// `func_800F5ECC` (`CameraWorld::player_pane`). The player's pane.
    fn player_pane(&mut self, player: PlayerSlot) -> i32;
    /// `func_800F5794` (`PlayerWorld::hit_sphere`). Where a hit sphere of the player is, and its
    /// radius.
    fn hit_sphere(&mut self, player: PlayerSlot, index: i32) -> (Vec3, f32);
    /// `func_800B99CC` (`bt_render::effects::tint::tint_active_scissor`). Tints the pane that is
    /// drawn into.
    fn tint_pane(&mut self, list: &mut DisplayList, alpha: i32, colour: [i32; 3]);
    /// `_sufreezy_entrypoint_4` (4d's `su/freezy`). Shatters the ice of a marker into pieces.
    fn shatter(&mut self, marker: MarkerId, pieces: i32);
}

/// The player's place, which the freeze and the feathers ask by slot (group 1's `PlayerWorld`).
pub trait PlayerPlacement {
    /// `func_800F5A00` (`PlayerWorld::player_position_of`). Where the player is.
    fn player_position(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_800F5F24` (`PlayerWorld::yaw_of`). The player's yaw.
    fn player_yaw(&mut self, player: PlayerSlot) -> f32;
}

/// What the freeze functions need of the world (plan §4, the stand-in `FreezeBounds`).
pub trait FreezeBounds:
    ActorWorld + EngineWorld + FreezeView + EffectActorWorld + FreezeServices + PlayerPlacement
{
}

impl<W> FreezeBounds for W where
    W: ActorWorld + EngineWorld + FreezeView + EffectActorWorld + FreezeServices + PlayerPlacement
{
}

/// The actor's state as a freeze state.
fn state_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> FreezeState {
    FreezeState(world.actors().get(actor).territory.kind_state() as i32)
}

/// The freeze's descriptor (`ch1pfreeze_entrypoint_0`, `D_80800420_ch1pfreeze`): its hooks. The
/// descriptor's data (ids, model, flags, the generic hooks) is initialised data of the build
/// (`bt_game`'s registration).
#[doc(alias = "ch1pfreeze_entrypoint_0")]
pub fn freeze_info<W: FreezeBounds>() -> ActorInfo<W> {
    let draw: DrawHook<W> = draw::<W>;
    ActorInfo {
        marker_kind: 0x158,
        actor_id: FREEZE_ACTOR,
        model: 0x75D,
        initial_state: 1,
        update: Some(update::<W>),
        draw: Some(draw),
        on_remove: Some(on_remove::<W>),
        first_update: Some(first_update::<W>),
        on_message: Some(on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The first update (`func_8080000C_ch1pfreeze`): nothing.
#[doc(alias = "func_8080000C_ch1pfreeze")]
pub fn first_update<W: FreezeBounds>(_world: &mut W, _actor: ActorIndex) {}

/// The removal (`func_80800014_ch1pfreeze`): before the shatter the frozen player is told it is
/// free.
#[doc(alias = "func_80800014_ch1pfreeze")]
pub fn on_remove<W: FreezeBounds>(world: &mut W, actor: ActorIndex) {
    if world.actors().get(actor).territory.kind_state() < 4 {
        let player = world.freeze_data(actor).player;
        world.send_interrupt(PlayerSlot(player as i32), UNFROZEN_INTERRUPT);
    }
}

/// The update (`func_80800054_ch1pfreeze`): growing fades the ice in and then holds it, shattering
/// fades it out and then removes the actor; the alpha follows the fade.
#[doc(alias = "func_80800054_ch1pfreeze")]
pub fn update<W: FreezeBounds>(world: &mut W, actor: ActorIndex) {
    match state_of(world, actor) {
        FreezeState::GROWING => {
            let delta = world.frame_time().delta();
            if countdown_step(&mut world.freeze_data_mut(actor).timer, delta) {
                enter_state(world, actor, FreezeState::HOLDING);
            }
            let data = world.freeze_data_mut(actor);
            data.fade = 1.0 - data.timer / data.duration;
        }
        FreezeState::SHATTERING => {
            let delta = world.frame_time().delta();
            if countdown_step(&mut world.freeze_data_mut(actor).timer, delta) {
                world.framework_mut().mark_for_deletion(actor);
                return;
            }
            let data = world.freeze_data_mut(actor);
            data.fade = data.timer / data.duration;
        }
        _ => {}
    }
    let data = world.freeze_data_mut(actor);
    data.alpha = truncate_to_i32(lerp(data.fade, 0.0, 128.0));
}

/// The draw (`func_8080014C_ch1pfreeze`): in the panes of the other players the ice is drawn in
/// three passes (the frozen player's three hit spheres: the first two give the size by their radius,
/// the third a quarter of the sum, turned on its side), nothing while it shatters; the frozen
/// player's own pane is tinted.
#[doc(alias = "func_8080014C_ch1pfreeze")]
pub fn draw<W: FreezeBounds>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    let FreezeData {
        player,
        fade,
        alpha,
        tint,
        ..
    } = *world.freeze_data(actor);
    let slot = PlayerSlot(player as i32);
    let pane = world.current_pane();
    if world.player_pane(slot) != pane {
        let mut sum = 0.0_f32;
        if state_of(world, actor) != FreezeState::SHATTERING {
            for pass in 0..3 {
                let (position, radius) = world.hit_sphere(slot, pass);
                let this = world.actors_mut().get_mut(actor);
                this.position = position;
                let mut size = radius;
                if pass != 2 {
                    this.rotation.x = 0.0;
                    sum += radius;
                } else {
                    size = sum * 0.25;
                    this.rotation.x = 90.0;
                }
                this.scale = fade * (size / ICE_UNIT);
                world.draw_actor_model(actor, list);
            }
        }
    } else {
        world.tint_pane(list, alpha, tint);
    }
}

/// The message handler (`func_80800294_ch1pfreeze`): message 4 shatters the ice (reply 1), any
/// other message replies 0.
#[doc(alias = "func_80800294_ch1pfreeze")]
pub fn on_message<W: FreezeBounds>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    if message != Message::STAND_TO {
        return 0;
    }
    enter_state(world, actor, FreezeState::SHATTERING);
    1
}

/// Enters a state (`func_808002D0_ch1pfreeze`). Growing: the tint, no alpha, a quarter of a
/// second, no ice. Holding: the actor is switched off. Shattering: the ice shatters, a quarter of
/// a second to fade out, the actor is switched on. Then the kind's table starts the state.
#[doc(alias = "func_808002D0_ch1pfreeze")]
pub fn enter_state<W: FreezeBounds>(world: &mut W, actor: ActorIndex, state: FreezeState) {
    match state {
        FreezeState::GROWING => {
            let data = world.freeze_data_mut(actor);
            data.tint = TINT;
            data.alpha = 0;
            data.timer = STATE_TIME;
            data.duration = STATE_TIME;
            data.fade = 0.0;
        }
        FreezeState::HOLDING => world.actors_mut().get_mut(actor).set_active(false),
        FreezeState::SHATTERING => {
            let marker = world
                .actors()
                .get(actor)
                .marker
                .expect("a freeze actor has a marker");
            world.shatter(marker, SHATTER_PIECES);
            let data = world.freeze_data_mut(actor);
            data.timer = STATE_TIME;
            data.duration = STATE_TIME;
            world.actors_mut().get_mut(actor).set_active(true);
        }
        _ => {}
    }
    world.start_state(actor, state.0);
}

/// Spawns the ice around a player (`ch1pfreeze_entrypoint_1`): at the player, turned as the
/// player is, growing; returns the actor's marker \[O6\].
///
/// # Panics
///
/// If the spawn fails or the actor has no marker (the original reads through NULL).
#[doc(alias = "ch1pfreeze_entrypoint_1")]
pub fn freeze_player<W: FreezeBounds>(world: &mut W, player: u32) -> MarkerId {
    let slot = PlayerSlot(player as i32);
    let position = world.player_position(slot);
    let actor = world
        .spawn_actor(FREEZE_ACTOR, &position, 0)
        .expect("the freeze actor is spawned");
    world.freeze_data_mut(actor).player = player;
    let yaw = world.player_yaw(slot);
    world.actors_mut().get_mut(actor).rotation.y = yaw;
    enter_state(world, actor, FreezeState::GROWING);
    world
        .actors()
        .get(actor)
        .marker
        .expect("a freeze actor has a marker")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn states_follow_the_kinds_numbers() {
        assert_eq!(FreezeState::GROWING, FreezeState(2));
        assert_eq!(FreezeState::HOLDING, FreezeState(3));
        assert_eq!(FreezeState::SHATTERING, FreezeState(4));
    }

    #[test]
    fn data_starts_empty() {
        let data = FreezeData::default();
        assert_eq!(data.tint, [0; 3]);
        assert_eq!(data.timer, 0.0);
        assert_eq!(FREEZE_ACTOR, ActorId(0x2C5));
    }
}
