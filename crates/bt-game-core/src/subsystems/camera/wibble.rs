//! `subsystems::camera::wibble` (TU `ch/camerawibble.c`, overlay `chcamerawibble`; plan `4d/l1/player_camera.md`, F36
//! to F38): a placed actor that shakes pane 0's lens with a sine, back and forth.
//!
//! | Original | Item |
//! |---|---|
//! | `chcamerawibble_entrypoint_0`, `D_808000E0_chcamerawibble` | [`wibble_kind`] |
//! | `func_8080000C_chcamerawibble` | [`wibble_first_update`] |
//! | `func_8080004C_chcamerawibble`, `func_8080006C_chcamerawibble` | [`wibble_update`] |
//!
//! - **\[D\]** The descriptor's data (the model, the ids, the flags and the generic hooks `func_80105834`,
//!   `func_8010A730` and `func_80107C2C`) is initialised data of the build; [`wibble_kind`] sets the update and the
//!   first update.
//! - **\[D\]** `func_8080004C` only forwards to `func_8080006C` (the actor passes through in `$a0`): one function,
//!   [`wibble_update`], with both aliases.
//! - The wibble's words are one view of the actor ([`Wibble`], I4): the speed in the kind's own state (+0x24), the
//!   amplitude in the actor's `target_yaw` (+0x54) and the phase in its `timer` (+0x58). The phase grows without bound,
//!   as in the C.

use crate::actors::framework::array::{Actor, ActorIndex};
use crate::actors::framework::kind::ActorInfo;
use crate::actors::framework::world::ActorWorld;
use bt_core::math::trig::sin_degrees;

/// Where the speed lies in the kind's own state (+0x24, the state starts at +0x18).
const SPEED_AT: usize = 0xC;
/// How much a unit of the instance number is of speed.
const SPEED_PER_INSTANCE: f32 = 10.0;
/// The pane the shake acts on.
const PANE: i32 = 0;

/// T3. The wibble's words in its actor, one view (R-4.8).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Wibble {
    /// +0x24: how fast the phase advances per unit of frame time.
    pub speed: f32,
    /// +0x54 (`target_yaw`): the shake's amplitude.
    pub amplitude: f32,
    /// +0x58 (`timer`): the sine's phase in degrees.
    pub phase: f32,
}

impl Wibble {
    /// The words of an actor.
    pub fn read(actor: &Actor) -> Self {
        Wibble {
            speed: f32::from_be_bytes(
                actor.local_raw()[SPEED_AT..SPEED_AT + 4]
                    .try_into()
                    .expect("four bytes"),
            ),
            amplitude: actor.target_yaw,
            phase: actor.timer,
        }
    }

    /// Stores the words into an actor.
    pub fn write(&self, actor: &mut Actor) {
        actor.local_raw_mut()[SPEED_AT..SPEED_AT + 4].copy_from_slice(&self.speed.to_be_bytes());
        actor.target_yaw = self.amplitude;
        actor.timer = self.phase;
    }
}

/// What the wibble asks of the rest of the game, one method per original callee that the oracle replaces by a stub
/// (R-reach).
pub trait WibbleServices: ActorWorld {
    /// `func_800D8FF8`. The frame's time.
    fn frame_delta(&mut self) -> f32;
    /// `func_800C4B90` (`Lens::add_shake`). Adds a shake to the lens of a pane: `fov_delta` to its field of view and
    /// `aspect_delta` to its aspect ratio.
    fn add_lens_shake(&mut self, pane: i32, fov_delta: f32, aspect_delta: f32);
}

/// F36. The wibble's kind (`chcamerawibble_entrypoint_0`, which returns the descriptor `D_808000E0_chcamerawibble`):
/// the update F38 and the first update F37; the framework's generic hooks are the build's.
#[doc(alias = "chcamerawibble_entrypoint_0")]
pub fn wibble_kind<W: WibbleServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(wibble_update::<W>),
        first_update: Some(wibble_first_update::<W>),
        ..ActorInfo::default()
    }
}

/// F37. The speed from the instance number (the behaviour's bits 15 to 7) times 10, the amplitude from the scale.
#[doc(alias = "func_8080000C_chcamerawibble")]
pub fn wibble_first_update<W: WibbleServices>(world: &mut W, actor: ActorIndex) {
    let actor = world.actors_mut().get_mut(actor);
    let mut wibble = Wibble::read(actor);
    wibble.speed = actor.behaviour.instance_number() as f32 * SPEED_PER_INSTANCE;
    wibble.amplitude = actor.scale;
    wibble.write(actor);
}

/// F38. The shake `sin(phase) * amplitude` on pane 0 (positive, then negated), then the phase advances by
/// `delta * speed` \[`func_8080004C` forwards to `func_8080006C`: D, K&R, the actor passes through; one function\].
#[doc(alias = "func_8080004C_chcamerawibble")]
#[doc(alias = "func_8080006C_chcamerawibble")]
pub fn wibble_update<W: WibbleServices>(world: &mut W, actor: ActorIndex) {
    let wibble = Wibble::read(world.actors().get(actor));
    let offset = sin_degrees(wibble.phase) * wibble.amplitude;
    world.add_lens_shake(PANE, offset, -offset);
    let delta = world.frame_delta();
    let mut wibble = wibble;
    wibble.phase += delta * wibble.speed;
    wibble.write(world.actors_mut().get_mut(actor));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::framework::array::Actor;
    use crate::actors::framework::flags::BehaviourFlags;

    #[test]
    fn the_words_live_in_the_actors_local_state_yaw_and_timer() {
        let wibble = Wibble {
            speed: 1.5,
            amplitude: 2.5,
            phase: 3.5,
        };
        let mut actor = Actor::default();
        wibble.write(&mut actor);
        assert_eq!(actor.local_raw()[0xC..0x10], 1.5f32.to_be_bytes());
        assert_eq!(actor.target_yaw, 2.5);
        assert_eq!(actor.timer, 3.5);
        assert_eq!(Wibble::read(&actor), wibble);
        assert!(actor.local_raw()[..0xC].iter().all(|&b| b == 0));
    }

    struct World {
        framework: crate::actors::framework::world::Framework,
    }

    impl ActorWorld for World {
        fn framework(&self) -> &crate::actors::framework::world::Framework {
            &self.framework
        }
        fn framework_mut(&mut self) -> &mut crate::actors::framework::world::Framework {
            &mut self.framework
        }
        fn kind_info(&mut self, _: crate::actors::framework::kind::KindRef) -> &ActorInfo<Self> {
            unreachable!()
        }
        fn kind_of(
            &mut self,
            _: crate::actors::framework::kind::ActorId,
        ) -> Option<crate::actors::framework::kind::KindRef> {
            unreachable!()
        }
    }

    impl WibbleServices for World {
        fn frame_delta(&mut self) -> f32 {
            0.5
        }
        fn add_lens_shake(&mut self, _: i32, _: f32, _: f32) {
            unreachable!()
        }
    }

    #[test]
    fn the_first_update_takes_speed_from_the_instance_and_amplitude_from_the_scale() {
        let actor = Actor {
            behaviour: BehaviourFlags(5 << 7),
            scale: 4.0,
            timer: 7.0,
            ..Actor::default()
        };
        let mut world = World {
            framework: crate::actors::framework::world::Framework {
                actors: crate::actors::framework::array::Actors::from_actors(vec![actor]),
                ..Default::default()
            },
        };
        wibble_first_update(&mut world, ActorIndex(0));
        let wibble = Wibble::read(world.actors().get(ActorIndex(0)));
        assert_eq!(
            wibble,
            Wibble {
                speed: 50.0,
                amplitude: 4.0,
                phase: 7.0
            }
        );
    }

    #[test]
    fn the_kind_sets_the_two_hooks_only() {
        let info = wibble_kind::<World>();
        assert!(std::ptr::fn_addr_eq(
            info.update.expect("update"),
            wibble_update::<World> as fn(&mut World, ActorIndex)
        ));
        assert!(std::ptr::fn_addr_eq(
            info.first_update.expect("first update"),
            wibble_first_update::<World> as fn(&mut World, ActorIndex)
        ));
    }
}
