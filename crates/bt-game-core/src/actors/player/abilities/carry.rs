//! The carried item (`Carry`).
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g6/shoes.md` fills it in. Step K0-c ports
//! [`Carry::held`] (`bahold_entrypoint_5`).

use crate::actors::framework::markers::MarkerId;

/// U2 T2. +0x9C (0x10 bytes).
#[derive(Default)]
pub struct Carry {
    pub height: f32,
    pub yaw_offset: f32,
    pub held: Option<MarkerId>,
    pub kept: bool,
}

impl Carry {
    /// The marker of what the player carries; none when the word is 0.
    #[must_use]
    #[doc(alias = "bahold_entrypoint_5")]
    pub fn held(&self) -> Option<MarkerId> {
        self.held
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_held_marker_is_handed_out() {
        let mut carry = Carry {
            height: 0.0,
            yaw_offset: 0.0,
            held: None,
            kept: false,
        };
        assert_eq!(carry.held(), None);
        carry.held = Some(MarkerId(9));
        assert_eq!(carry.held(), Some(MarkerId(9)));
    }
}
