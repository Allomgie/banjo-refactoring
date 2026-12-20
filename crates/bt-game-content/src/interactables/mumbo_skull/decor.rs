//! The decorative skulls around Mumbo's skull (`overlays/ch/mumbo/skulls.c`, overlay
//! `chmumboskulls`): each picks its model by its placement value (0x32 plus its number) and is
//! otherwise inert. The overlay's update (`func_8080002C`) is empty; its slot holds the
//! framework's empty hook.

use crate::interactables::breakables::BreakablesWorld;
use crate::interactables::kind_data;
use bt_game_core::actors::framework::KindEntry;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::ActorInfo;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::world::scene::DrawLayer;

/// The first skull's placement value; the value less this indexes the models.
const FIRST_VARIANT: u32 = 0x32;

/// The decor's ROM content: the model of each skull.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SkullDecorData {
    /// `D_80800108_chmumboskulls`.
    pub models: Vec<u16>,
}

/// The decor's entry for the registry.
pub fn entry<W: BreakablesWorld>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(344, 0x808000C0),
        info: info::<W>,
    }
}

/// The decor's descriptor: the hooks of this module.
#[doc(alias = "chmumboskulls_entrypoint_0")]
pub fn info<W: BreakablesWorld>() -> ActorInfo<W> {
    ActorInfo {
        first_update: Some(first_update::<W>),
        on_message: Some(on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The decor's empty function (`func_8080002C`): the original does nothing, so the descriptor has no hook for it.
#[doc(alias = "func_8080002C_chmumboskulls")]
pub fn nothing() {}

/// The skull is drawn on the solid layer.
#[doc(alias = "func_8080000C_chmumboskulls")]
pub fn first_update<W: BreakablesWorld>(world: &mut W, actor: ActorIndex) {
    world.set_draw_layer(actor, DrawLayer::SOLID);
}

/// The skull takes its model when it is activated, and turns solid.
#[doc(alias = "func_80800034_chmumboskulls")]
pub fn on_message<W: BreakablesWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    if message != Message::ACTIVATED {
        return 0;
    }
    set_model_of_variant(world, actor);
    world.set_prop_flag(actor);
    1
}

/// Gives the skull the model of its number.
///
/// # Panics
///
/// \[G\] For a placement value outside the four skulls (the original reads past its table): "the
/// skull decor has no model for its placement value".
#[doc(alias = "func_8080007C_chmumboskulls")]
pub fn set_model_of_variant<W: BreakablesWorld>(world: &mut W, actor: ActorIndex) {
    let variant = world.actors().get(actor).behaviour.placement_value();
    let model = *variant
        .checked_sub(FIRST_VARIANT)
        .and_then(|number| {
            world
                .content()
                .interactables
                .skull_decor
                .models
                .get(number as usize)
        })
        .expect("the skull decor has no model for its placement value");
    world.set_model(actor, model, 0);
}
