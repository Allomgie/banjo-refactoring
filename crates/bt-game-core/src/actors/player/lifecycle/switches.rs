//! The component switches' block `ComponentSwitches` and its functions (`core2/baphysics.c`).
//!
//! The block at +0xC4 of a player: one byte per optional component, which the player updates
//! only while it is on. This step (4c K0-a) ports [`ComponentSwitches::get`] (`func_8009AD78`)
//! and [`ComponentSwitches::set`] (`func_8009ADF0`); the rest of the wave 4c adds
//! [`ComponentSwitches::clear`] (`func_8009AD90`).
//!
//! Equivalence decisions:
//!
//! * The component is the [`OptionalComponent`] of the block's slots 2 to 14; the original takes
//!   any index and the callers pass those.
//! * [`ComponentSwitches::set`] stores the low byte of its argument (O1), not a `bool`.

use crate::actors::player::OptionalComponent;

/// The component switches' block (+0xC4, 0xF bytes) \[O1\].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct ComponentSwitches {
    pub bytes: [u8; OptionalComponent::SLOTS],
}

impl ComponentSwitches {
    /// The component's switch byte as it is stored.
    #[doc(alias = "func_8009AD78")]
    pub fn get(&self, component: OptionalComponent) -> u8 {
        self.bytes[component as usize]
    }

    /// Switches every component off: the 15 bytes are zeroed.
    #[doc(alias = "func_8009AD90")]
    pub fn clear(&mut self) {
        self.bytes = [0; OptionalComponent::SLOTS];
    }

    /// Stores the low byte of `on` as the component's switch.
    #[doc(alias = "func_8009ADF0")]
    pub fn set(&mut self, component: OptionalComponent, on: u32) {
        self.bytes[component as usize] = on as u8;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_stores_the_low_byte_and_get_hands_it_out() {
        let mut switches = ComponentSwitches {
            bytes: [0; OptionalComponent::SLOTS],
        };
        switches.set(OptionalComponent::Shoes, 0x1_02);
        assert_eq!(switches.get(OptionalComponent::Shoes), 2);
        assert_eq!(switches.get(OptionalComponent::Carry), 0);
        switches.set(OptionalComponent::Duo, 1);
        assert_eq!(switches.bytes[2], 1);
        switches.clear();
        assert_eq!(switches.bytes, [0; OptionalComponent::SLOTS]);
    }
}
