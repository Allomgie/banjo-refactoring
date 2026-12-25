//! What the oracle's cases cannot reach (rule 20): the minion that does not spawn. The world answers
//! with values that are made up.

use super::{InteriorServices, spawn_minion};
use crate::state::{Content, ContentWorld};
use bt_core::math::vec3::{IntVec3, Vec3};
use bt_game_core::actors::framework::Framework;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{
    ActorId, ActorInfo, KindFlags, KindRef, SpawnArgument,
};
use bt_game_core::actors::framework::kit::audio::SoundDesc;
use bt_game_core::actors::framework::kit::marker::FoundProp;
use bt_game_core::actors::framework::props::NodeProp;
use bt_game_core::actors::framework::world::ActorWorld;
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::subsystems::ui::HudItem;
use bt_render::gfx::display_list::DisplayList;

/// A world in which nothing spawns.
struct TestWorld {
    framework: Framework,
    content: Content,
    kinds: ActorInfo<Self>,
}

fn spawn_none(
    _: &mut TestWorld,
    _: &IntVec3,
    _: i32,
    _: KindRef,
    _: SpawnArgument,
) -> Option<ActorIndex> {
    None
}

impl ActorWorld for TestWorld {
    fn framework(&self) -> &Framework {
        &self.framework
    }
    fn framework_mut(&mut self) -> &mut Framework {
        &mut self.framework
    }
    fn kind_info(&mut self, _: KindRef) -> &ActorInfo<Self> {
        &self.kinds
    }
    fn kind_of(&mut self, id: ActorId) -> Option<KindRef> {
        Some(KindRef(id.0))
    }
}

impl ContentWorld for TestWorld {
    fn content(&self) -> &Content {
        &self.content
    }
    fn content_mut(&mut self) -> &mut Content {
        &mut self.content
    }
}

impl InteriorServices for TestWorld {
    fn keep_theme_phase(&mut self) {}
    fn show_counter(&mut self, _: HudItem, _: u32, _: u32) {}
    fn count_progress_flags(&mut self, _: GameFlag, _: i32) -> i32 {
        0
    }
    fn update_loop_sound(
        &mut self,
        _: ActorIndex,
        _: Option<&Vec3>,
        _: bool,
        _: SoundDesc,
    ) -> bool {
        true
    }
    fn start_animation(&mut self, _: ActorIndex, _: AnimationIndex) {}
    fn props_of_id_and_selector(&mut self, _: i32, selector: i32) -> Vec<FoundProp> {
        vec![FoundProp {
            position: Vec3::ZERO,
            selector,
            yaw: 10.0,
            scale: 1.0,
        }]
    }
    fn set_lighting_options(&mut self, _: ActorIndex, _: KindFlags, _: Option<&NodeProp>) {}
    fn set_standard_draw(&mut self, _: ActorIndex, _: &mut DisplayList) {}
}

#[test]
#[should_panic(expected = "interior: minion spawn failed")]
fn a_minion_that_does_not_spawn_stops_the_game() {
    let mut world = TestWorld {
        framework: Framework::default(),
        content: Content::default(),
        kinds: ActorInfo {
            spawn: Some(spawn_none),
            ..ActorInfo::default()
        },
    };
    spawn_minion(&mut world, 7);
}
