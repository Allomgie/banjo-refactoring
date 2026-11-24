//! The component switches' block `ComponentSwitches` and its functions.
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g2/lifecycle.md` fills it in
//! its own step (nothing is ported here yet).

use crate::actors::player::OptionalComponent;

/// The component switches' block (+0xC4, 0xF bytes) \[O1\].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComponentSwitches {
    pub bytes: [u8; OptionalComponent::SLOTS],
}
