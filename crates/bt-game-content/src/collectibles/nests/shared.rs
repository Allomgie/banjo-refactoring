//! What the nests ask of the rest of the game.
//!
//! One narrow trait, [`NestsServices`] (rule 19, 19a): one method per original callee that leaves the content and whose
//! port item is not bound by `ActorWorld`. Each method's doc names the original function, the port item it stands for
//! and its bound; `bt_game` forwards the methods to those items.
//!
//! The kinds reach the actor's own fields, the flag views, `Actor::set_active`, the kit's fade accessors
//! (`Actor::start_fade_in`, `set_alpha_and_stop_fade`), `set_target_classes`, `markers`' collidable switch and the
//! services of [`PickupKindsServices`] (the first-time text, the tracks, the sparkle, the timer, the random draws, the
//! interrupt with a value) directly.

use bt_game_core::actors::framework::animation::shared::SharedAnimation;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::world::AssetRef;
use bt_game_core::actors::player::{AbilityId, PlayerSlot};
use bt_game_core::collectibles::{CollectibleCategory, CollectibleRef};
use bt_game_core::world::manager::LevelId;
use bt_render::gfx::display_list::DisplayList;

use crate::collectibles::pickups::shared::PickupKindsServices;

/// What the nests ask of the game, one method per original callee that the oracle replaces by a stub (R-reach).
pub trait NestsServices: PickupKindsServices {
    /// `_subaddiesect_entrypoint_1`: the map section whose box holds the actor's position, -1 for none
    /// (`kit::section::section_of`; bound `ActorWorld + SpatialWorld`).
    fn section_of(&mut self, actor: ActorIndex) -> i32;
    /// `_subaddiesect_entrypoint_2`: casts against the models of a section from the actor's place; whether it hit
    /// (`kit::section::probe_section_floor`; bound `ActorWorld + SpatialWorld`).
    fn probe_section_floor(&mut self, actor: ActorIndex, section: i32, snap_to_floor: bool)
    -> bool;
    /// `func_800F7664`: gives the player an item, an amount of it (`state_machine::requests::give_item`; bound
    /// `SendBounds`).
    fn give_item(&mut self, player: PlayerSlot, item: i32, amount: i32);
    /// `func_800F7150`: whether the player has the egg kind 7 selected (`player::api::state::has_egg_kind_7`; bound
    /// `PlayersState`).
    fn has_egg_kind_7(&mut self, player: PlayerSlot) -> bool;
    /// `func_800D3948`: whether the game runs in multiplayer (`SessionWorld::is_multiplayer`; bound `SessionWorld`).
    fn in_multiplayer(&mut self) -> bool;
    /// `func_800D0B68`: 1 if the registry's item is collected, 0 if not, -1 if it has no flag
    /// (`registry::collected_state`; bound `CollectibleServices`).
    fn collected_state(&mut self, item: CollectibleRef) -> i32;
    /// `func_800D13E8`: the number of the note nest before the first of a level's, 0 for a category that is not the
    /// notes (`Collectibles::notes_before_world`; reached through the collectibles' state).
    fn notes_before_world(&mut self, category: CollectibleCategory, level: LevelId) -> i32;
    /// `D_8012762C`: the level the game is in (`ManagerWorld::current_level`; state, not a call).
    fn current_level(&mut self) -> LevelId;
    /// `func_800C6E38`: whether the player has learned an ability (`Progress::ability_learned`; bound
    /// `ProgressWorld`).
    fn ability_learned(&mut self, ability: AbilityId) -> bool;
    /// `func_8010DC50`: one more actor uses a shared animation (`animation::shared::acquire_shared`; bound
    /// `AnimationWorld + EngineWorld + ModelRenderWorld + SharedAnimationTable`).
    fn acquire_shared(&mut self, animation: SharedAnimation);
    /// `func_8010DCB4`: one actor less uses a shared animation (`animation::shared::release_shared`; bound
    /// `AnimationWorld + EngineWorld + ModelRenderWorld`).
    fn release_shared(&mut self, animation: SharedAnimation);
    /// `func_8010DD20`: poses the actor's model with a shared animation (`animation::shared::apply_shared`; bound
    /// `DrawWorld + GfxWorld + SharedAnimationTable`).
    fn apply_shared(&mut self, actor: ActorIndex, animation: SharedAnimation, model: AssetRef);
    /// `_subaddieDll_entrypoint_4`: resets the actor's activity radius, to the whole map with `everywhere`
    /// (`kit::util::reset_activity_radius`; D-W5-52: the original reads the kind's descriptor through the actor's kind
    /// pointer, which the narrow case cannot hold).
    fn reset_activity_radius(&mut self, actor: ActorIndex, everywhere: bool);
    /// `func_800D674C`, `func_80101970`, `func_80106A98`, `func_800DF830`, `func_800DF410` and `func_800DE448`: draws
    /// the nests' shared model (slot 0x85C) at the actor's place turned by `yaw` about the vertical, with the
    /// actor's fade `alpha` (the model asset cache, `set_draw_distance_of`, `choose_lighting_mode`,
    /// `ModelSettings::set_render_mode(1)`, `set_env_alpha`, `ModelDraw::draw`; bound `ModelRenderWorld +
    /// DrawWorld + ManagerWorld`). Whether it drew.
    fn draw_nest_model(&mut self, actor: ActorIndex, yaw: f32, alpha: u8) -> bool;
    /// `func_801018A4`: the draw of an actor whose kind sets itself up by message
    /// (`model_draw::draw_with_message_setup`; bound `DrawWorld + ManagerWorld`).
    fn draw_with_message_setup(&mut self, actor: ActorIndex, list: &mut DisplayList);
    /// `func_800DF3E0`: sets every part selector of the model to 0 (`ModelSettings::clear_part_selectors`; bound
    /// `ModelRenderWorld`).
    fn clear_part_selectors(&mut self);
    /// `func_800DF744`: sets a part selector of the model (`ModelSettings::set_part_selector`; bound
    /// `ModelRenderWorld`).
    fn set_part_selector(&mut self, part: i32, value: i32);
}

/// An implementation of [`NestsServices`] for a test world that never reaches the nests' services (the pickups'
/// registry test builds the family's kinds with it).
#[cfg(test)]
macro_rules! unreachable_nests_services {
    ($world:ty) => {
        const _: () = {
            use bt_game_core::actors::framework::animation::shared::SharedAnimation;
            use bt_game_core::actors::framework::array::ActorIndex;
            use bt_game_core::actors::framework::world::AssetRef;
            use bt_game_core::actors::player::{AbilityId, PlayerSlot};
            use bt_game_core::collectibles::{CollectibleCategory, CollectibleRef};
            use bt_game_core::world::manager::LevelId;
            use bt_render::gfx::display_list::DisplayList;

            impl $crate::collectibles::nests::shared::NestsServices for $world {
                fn section_of(&mut self, _: ActorIndex) -> i32 {
                    unreachable!("the pickups' tests do not reach the nests' services")
                }
                fn probe_section_floor(&mut self, _: ActorIndex, _: i32, _: bool) -> bool {
                    unreachable!("the pickups' tests do not reach the nests' services")
                }
                fn give_item(&mut self, _: PlayerSlot, _: i32, _: i32) {
                    unreachable!("the pickups' tests do not reach the nests' services")
                }
                fn has_egg_kind_7(&mut self, _: PlayerSlot) -> bool {
                    unreachable!("the pickups' tests do not reach the nests' services")
                }
                fn in_multiplayer(&mut self) -> bool {
                    unreachable!("the pickups' tests do not reach the nests' services")
                }
                fn collected_state(&mut self, _: CollectibleRef) -> i32 {
                    unreachable!("the pickups' tests do not reach the nests' services")
                }
                fn notes_before_world(&mut self, _: CollectibleCategory, _: LevelId) -> i32 {
                    unreachable!("the pickups' tests do not reach the nests' services")
                }
                fn current_level(&mut self) -> LevelId {
                    unreachable!("the pickups' tests do not reach the nests' services")
                }
                fn ability_learned(&mut self, _: AbilityId) -> bool {
                    unreachable!("the pickups' tests do not reach the nests' services")
                }
                fn acquire_shared(&mut self, _: SharedAnimation) {
                    unreachable!("the pickups' tests do not reach the nests' services")
                }
                fn release_shared(&mut self, _: SharedAnimation) {
                    unreachable!("the pickups' tests do not reach the nests' services")
                }
                fn apply_shared(&mut self, _: ActorIndex, _: SharedAnimation, _: AssetRef) {
                    unreachable!("the pickups' tests do not reach the nests' services")
                }
                fn reset_activity_radius(&mut self, _: ActorIndex, _: bool) {
                    unreachable!("the pickups' tests do not reach the nests' services")
                }
                fn draw_nest_model(&mut self, _: ActorIndex, _: f32, _: u8) -> bool {
                    unreachable!("the pickups' tests do not reach the nests' services")
                }
                fn draw_with_message_setup(&mut self, _: ActorIndex, _: &mut DisplayList) {
                    unreachable!("the pickups' tests do not reach the nests' services")
                }
                fn clear_part_selectors(&mut self) {
                    unreachable!("the pickups' tests do not reach the nests' services")
                }
                fn set_part_selector(&mut self, _: i32, _: i32) {
                    unreachable!("the pickups' tests do not reach the nests' services")
                }
            }
        };
    };
}
#[cfg(test)]
pub(crate) use unreachable_nests_services;
