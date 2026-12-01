//! The memory of a state family (`bastatemem`, `overlays/ba/statemem.c`): its functions.

use crate::actors::player::Player;
use crate::actors::player::states::memory::StateMemory;
use bt_render::animation::AnimationEvaluator;

impl<W: AnimationEvaluator> Player<W> {
    /// Holds the memory a state family allocates (`bastatemem_entrypoint_0`; the variant is the
    /// original's size). The original replaces the pointer without freeing the old block.
    #[doc(alias = "bastatemem_entrypoint_0")]
    pub fn hold_state_memory(&mut self, memory: StateMemory) {
        self.state_memory = Some(memory);
    }

    /// Lets go of the memory (`bastatemem_entrypoint_1`, which frees the block and clears the
    /// pointer, and `_3`, which only clears it: the memory is owned).
    #[doc(alias = "bastatemem_entrypoint_1")]
    #[doc(alias = "bastatemem_entrypoint_3")]
    pub fn release_state_memory(&mut self) {
        self.state_memory = None;
    }
}
