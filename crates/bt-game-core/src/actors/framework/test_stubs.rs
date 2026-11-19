//! Test-only stubs of the up-calls a test world never reaches: each macro
//! expands to the methods the production trait requires and a unit-test world
//! does not need, with `unreachable!` bodies, so that an unexpected call is a
//! test failure and the production trait stays fully checked.

macro_rules! unreached_actor_world {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn kind_of(
            &mut self,
            actor_id: crate::actors::framework::kind::ActorId,
        ) -> Option<crate::actors::framework::kind::KindRef> {
            unreachable!(concat!("ActorWorld::kind_of is not called by ", $who))
        }
    };
}

macro_rules! unreached_engine_world {
    ($who:literal) => {
        fn timed_calls_mut(&mut self) -> &mut bt_core::time::TimedQueue<Self> {
            unreachable!(concat!(
                "EngineWorld::timed_calls_mut is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn frame_time(&self) -> &bt_core::time::FrameTime {
            unreachable!(concat!("EngineWorld::frame_time is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn frame_counter(&self) -> &bt_core::time::FrameCounter {
            unreachable!(concat!(
                "EngineWorld::frame_counter is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn matrix_stack_mut(&mut self) -> &mut bt_core::math::matrix_stack::MatrixStack {
            unreachable!(concat!(
                "EngineWorld::matrix_stack_mut is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn pose_cache_mut(&mut self) -> &mut bt_render::animation::pose_cache::PoseCache {
            unreachable!(concat!(
                "EngineWorld::pose_cache_mut is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn animation_settings(&self) -> &bt_assets::anim::AnimationSettings {
            unreachable!(concat!(
                "EngineWorld::animation_settings is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn model_points(
            &self,
            points: bt_render::model::settings::ModelPointsHandle,
        ) -> &bt_render::model::points::ModelPoints {
            unreachable!(concat!("EngineWorld::model_points is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn add_model_points(
            &mut self,
            points: bt_render::model::points::ModelPoints,
        ) -> bt_render::model::settings::ModelPointsHandle {
            unreachable!(concat!(
                "EngineWorld::add_model_points is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn remove_model_points(
            &mut self,
            points: bt_render::model::settings::ModelPointsHandle,
        ) -> bt_render::model::points::ModelPoints {
            unreachable!(concat!(
                "EngineWorld::remove_model_points is not called by ",
                $who
            ))
        }
        unreached_engine_input!($who);
    };
}

// No unit-test world leaves the zone queries unreached since step K0-g3 ported
// `kit::zone`, which calls them; the macro stays for the worlds that will.
#[allow(unused_macros)]
macro_rules! unreached_scene_world {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn environment_zone_at(
            &mut self,
            position: &bt_core::math::vec3::Vec3,
            previous: u8,
        ) -> u8 {
            unreachable!(concat!(
                "SceneWorld::environment_zone_at is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn environment_zone_flag(&mut self, zone: u8) -> u8 {
            unreachable!(concat!(
                "SceneWorld::environment_zone_flag is not called by ",
                $who
            ))
        }
        unreached_scene_extras!($who);
    };
}

macro_rules! unreached_cutscene_world {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn cutscene_playing(&mut self) -> bool {
            unreachable!(concat!(
                "CutsceneWorld::cutscene_playing is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn cutscene_id(&mut self) -> i32 {
            unreachable!(concat!(
                "CutsceneWorld::cutscene_id is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn cutscene_runs(&mut self, cutscene: i32) -> bool {
            unreachable!(concat!(
                "CutsceneWorld::cutscene_runs is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn ending_cutscene_runs(&mut self) -> bool {
            unreachable!(concat!(
                "CutsceneWorld::ending_cutscene_runs is not called by ",
                $who
            ))
        }
        unreached_cutscene_extras!($who);
    };
}

macro_rules! unreached_mesh_fx_world {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn acquire_mesh_fx(&mut self, actor: crate::actors::framework::array::ActorIndex) {
            unreachable!(concat!(
                "MeshFxWorld::acquire_mesh_fx is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn release_mesh_fx(&mut self, actor: crate::actors::framework::array::ActorIndex) {
            unreachable!(concat!(
                "MeshFxWorld::release_mesh_fx is not called by ",
                $who
            ))
        }
    };
}

macro_rules! unreached_path_world {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn find_path_through(
            &mut self,
            from: &bt_core::math::vec3::IntVec3,
            to: &bt_core::math::vec3::IntVec3,
        ) -> i32 {
            unreachable!(concat!(
                "PathWorld::find_path_through is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn find_path_at(&mut self, position: &bt_core::math::vec3::IntVec3) -> i32 {
            unreachable!(concat!("PathWorld::find_path_at is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn acquire_path_follower(&mut self, actor: crate::actors::framework::array::ActorIndex) {
            unreachable!(concat!(
                "PathWorld::acquire_path_follower is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_follower_path(
            &mut self,
            actor: crate::actors::framework::array::ActorIndex,
            path: i32,
            parameter: f32,
        ) {
            unreachable!(concat!(
                "PathWorld::set_follower_path is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn path_parameter(&mut self, path: i32, point: &bt_core::math::vec3::Vec3) -> f32 {
            unreachable!(concat!("PathWorld::path_parameter is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn path_follower_state(
            &mut self,
            actor: crate::actors::framework::array::ActorIndex,
        ) -> crate::actors::framework::snapshot::PathFollowerState {
            unreachable!(concat!(
                "PathWorld::path_follower_state is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn restore_path_follower(
            &mut self,
            staged: &mut crate::actors::framework::array::Actor,
            state: &crate::actors::framework::snapshot::PathFollowerState,
        ) {
            unreachable!(concat!(
                "PathWorld::restore_path_follower is not called by ",
                $who
            ))
        }
        unreached_path_extras!($who);
    };
}

macro_rules! unreached_model_world {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn asset_if_cached(
            &mut self,
            id: u16,
        ) -> Option<crate::actors::framework::world::AssetRef> {
            unreachable!(concat!(
                "ModelWorld::asset_if_cached is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn hold_asset(&mut self, id: u16, hold: bool) {
            unreachable!(concat!("ModelWorld::hold_asset is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn texture_slot_of(&mut self, id: u16) -> u8 {
            unreachable!(concat!(
                "ModelWorld::texture_slot_of is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn asset_type(&mut self, id: u16) -> u32 {
            unreachable!(concat!("ModelWorld::asset_type is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn model_section(
            &mut self,
            model: crate::actors::framework::world::AssetRef,
            section: bt_assets::model::Section,
        ) -> Option<crate::actors::framework::world::ModelSectionRef> {
            unreachable!(concat!("ModelWorld::model_section is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn model_vertices(
            &mut self,
            model: crate::actors::framework::world::AssetRef,
        ) -> crate::actors::framework::world::VertexBufferRef {
            unreachable!(concat!(
                "ModelWorld::model_vertices is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn vertex_radii(
            &self,
            vertices: crate::actors::framework::world::VertexBufferRef,
        ) -> (u16, u16) {
            unreachable!(concat!("ModelWorld::vertex_radii is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn max_horizontal_extent(
            &mut self,
            vertices: crate::actors::framework::world::VertexBufferRef,
        ) -> i32 {
            unreachable!(concat!(
                "ModelWorld::max_horizontal_extent is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn vertex_bounds(
            &mut self,
            vertices: crate::actors::framework::world::VertexBufferRef,
        ) -> (bt_core::math::vec3::IntVec3, bt_core::math::vec3::IntVec3) {
            unreachable!(concat!("ModelWorld::vertex_bounds is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn vertex_centre_and_radius(
            &mut self,
            vertices: crate::actors::framework::world::VertexBufferRef,
        ) -> (bt_core::math::vec3::Vec3, f32) {
            unreachable!(concat!(
                "ModelWorld::vertex_centre_and_radius is not called by ",
                $who
            ))
        }
        unreached_model_extras!($who);
    };
}

macro_rules! unreached_spatial_world {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn map_segment_hit(
            &mut self,
            from: &bt_core::math::vec3::Vec3,
            to: &mut bt_core::math::vec3::Vec3,
            normal: &mut bt_core::math::vec3::Vec3,
            skip: crate::world::spatial::SurfaceFlags,
        ) -> Option<crate::world::spatial::TriangleHit> {
            unreachable!(concat!(
                "SpatialWorld::map_segment_hit is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn territory_volume_at(
            &mut self,
            position: &bt_core::math::vec3::Vec3,
            group: i32,
            first_try: i32,
        ) -> i32 {
            unreachable!(concat!(
                "SpatialWorld::territory_volume_at is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn territory_group_at(&mut self, position: &bt_core::math::vec3::Vec3) -> i32 {
            unreachable!(concat!(
                "SpatialWorld::territory_group_at is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn last_hit_vertices(&mut self) -> [bt_core::math::vec3::Vec3; 3] {
            unreachable!(concat!(
                "SpatialWorld::last_hit_vertices is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn last_hit_colours(&mut self) -> [[u8; 4]; 3] {
            unreachable!(concat!(
                "SpatialWorld::last_hit_colours is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn cubes_around(
            &mut self,
            position: &bt_core::math::vec3::Vec3,
        ) -> Vec<crate::actors::framework::world::CubeRef> {
            unreachable!(concat!(
                "SpatialWorld::cubes_around is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn cubes_around_and_outside(
            &mut self,
            position: &bt_core::math::vec3::Vec3,
        ) -> Vec<crate::actors::framework::world::CubeRef> {
            unreachable!(concat!(
                "SpatialWorld::cubes_around_and_outside is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn node_range(
            &self,
            cube: crate::actors::framework::world::CubeRef,
        ) -> crate::actors::framework::props::PropRange {
            unreachable!(concat!("SpatialWorld::node_range is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn node_range_mut(
            &mut self,
            cube: crate::actors::framework::world::CubeRef,
        ) -> &mut crate::actors::framework::props::PropRange {
            unreachable!(concat!(
                "SpatialWorld::node_range_mut is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn prop_range(
            &self,
            cube: crate::actors::framework::world::CubeRef,
        ) -> crate::actors::framework::props::PropRange {
            unreachable!(concat!("SpatialWorld::prop_range is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn prop_range_mut(
            &mut self,
            cube: crate::actors::framework::world::CubeRef,
        ) -> &mut crate::actors::framework::props::PropRange {
            unreachable!(concat!(
                "SpatialWorld::prop_range_mut is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn plain_node_count_mut(
            &mut self,
            cube: crate::actors::framework::world::CubeRef,
        ) -> &mut u8 {
            unreachable!(concat!(
                "SpatialWorld::plain_node_count_mut is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn node_by_placement(
            &mut self,
            placement: u32,
        ) -> Option<crate::actors::framework::props::NodePropRef> {
            unreachable!(concat!(
                "SpatialWorld::node_by_placement is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn node_and_cube_by_placement(
            &mut self,
            placement: u32,
        ) -> Option<(
            crate::actors::framework::props::NodePropRef,
            crate::actors::framework::world::CubeRef,
        )> {
            unreachable!(concat!(
                "SpatialWorld::node_and_cube_by_placement is not called by ",
                $who
            ))
        }
        unreached_spatial_extras!($who);
    };
}

macro_rules! unreached_engine_input {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn input(&self) -> &bt_input::controller::InputState {
            unreachable!(concat!("EngineWorld::input is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn rumble_mut(&mut self) -> &mut bt_input::controller::Rumble {
            unreachable!(concat!("EngineWorld::rumble_mut is not called by ", $who))
        }
    };
}

macro_rules! unreached_scene_extras {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn map_light_state(&mut self) -> i32 {
            unreachable!(concat!(
                "SceneWorld::map_light_state is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn far_distance(&mut self) -> i32 {
            unreachable!(concat!("SceneWorld::far_distance is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn init_draw_lists(&mut self) {
            unreachable!(concat!(
                "SceneWorld::init_draw_lists is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn free_draw_lists(&mut self) {
            unreachable!(concat!(
                "SceneWorld::free_draw_lists is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn clear_draw_lists(&mut self) {
            unreachable!(concat!(
                "SceneWorld::clear_draw_lists is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn add_to_draw_list(
            &mut self,
            prop: crate::actors::framework::props::CubePropRef,
            layer: crate::world::scene::DrawLayer,
            reference: &bt_core::math::vec3::ShortVec3,
        ) {
            unreachable!(concat!(
                "SceneWorld::add_to_draw_list is not called by ",
                $who
            ))
        }
    };
}

macro_rules! unreached_cutscene_extras {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn cutscene_map(&mut self) -> crate::world::manager::MapId {
            unreachable!(concat!(
                "CutsceneWorld::cutscene_map is not called by ",
                $who
            ))
        }
    };
}

macro_rules! unreached_camera_world {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn fix_camera(&mut self, camera: Option<crate::subsystems::camera::CameraRef>, place: i32) {
            unreachable!(concat!("CameraWorld::fix_camera is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn snap_player_camera(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "CameraWorld::snap_player_camera is not called by ",
                $who
            ))
        }
    };
}

macro_rules! unreached_path_extras {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn follow_path(&mut self, actor: crate::actors::framework::array::ActorIndex) {
            unreachable!(concat!("PathWorld::follow_path is not called by ", $who))
        }
    };
}

macro_rules! unreached_model_extras {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn asset_cached(&mut self, id: u16) -> bool {
            unreachable!(concat!("ModelWorld::asset_cached is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn sprite_format_flags(
            &mut self,
            sprite: Option<crate::actors::framework::world::AssetRef>,
        ) -> u32 {
            unreachable!(concat!(
                "ModelWorld::sprite_format_flags is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn joint_position(
            &mut self,
            skeleton: crate::actors::framework::world::ModelSectionRef,
            bone: i32,
        ) -> Option<bt_core::math::vec3::Vec3> {
            unreachable!(concat!(
                "ModelWorld::joint_position is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn palette_colours(
            &self,
            palette: crate::actors::framework::world::AssetRef,
        ) -> [u32; 512] {
            unreachable!(concat!(
                "ModelWorld::palette_colours is not called by ",
                $who
            ))
        }
    };
}

macro_rules! unreached_spatial_extras {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn props_with_id(
            &mut self,
            id: i32,
            limit: usize,
        ) -> Vec<crate::actors::framework::props::NodePropRef> {
            unreachable!(concat!(
                "SpatialWorld::props_with_id is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn props_with_ids(
            &mut self,
            ids: &[i32],
            limit: usize,
        ) -> Vec<crate::actors::framework::props::NodePropRef> {
            unreachable!(concat!(
                "SpatialWorld::props_with_ids is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn first_prop_with_id(
            &mut self,
            id: i32,
            near: Option<&bt_core::math::vec3::IntVec3>,
        ) -> Option<crate::actors::framework::props::NodePropRef> {
            unreachable!(concat!(
                "SpatialWorld::first_prop_with_id is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn nearest_prop(
            &mut self,
            position: &bt_core::math::vec3::IntVec3,
            kind: i32,
            radius: i32,
        ) -> Option<(
            crate::actors::framework::world::CubeRef,
            crate::actors::framework::props::CubePropRef,
        )> {
            unreachable!(concat!(
                "SpatialWorld::nearest_prop is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn territory_group_count(&mut self) -> i32 {
            unreachable!(concat!(
                "SpatialWorld::territory_group_count is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn territory_volume_count(&mut self, group: i32) -> u32 {
            unreachable!(concat!(
                "SpatialWorld::territory_volume_count is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn territory_blocker_count(&mut self, group: i32) -> u8 {
            unreachable!(concat!(
                "SpatialWorld::territory_blocker_count is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn territory_volume(
            &mut self,
            group: i32,
            volume: i32,
        ) -> crate::world::spatial::ZoneVolume {
            unreachable!(concat!(
                "SpatialWorld::territory_volume is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn territory_blocker(
            &mut self,
            group: i32,
            blocker: i32,
        ) -> crate::world::spatial::ZoneVolume {
            unreachable!(concat!(
                "SpatialWorld::territory_blocker is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn territory_volume_has_walls(&mut self, group: i32, volume: i32) -> bool {
            unreachable!(concat!(
                "SpatialWorld::territory_volume_has_walls is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn section_holds_point(&mut self, section: i32) -> bool {
            unreachable!(concat!(
                "SpatialWorld::section_holds_point is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn section_at(&mut self, position: &bt_core::math::vec3::Vec3) -> i32 {
            unreachable!(concat!("SpatialWorld::section_at is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn section_segment_hit(
            &mut self,
            section: i32,
            from: &bt_core::math::vec3::Vec3,
            to: &mut bt_core::math::vec3::Vec3,
            normal: &mut bt_core::math::vec3::Vec3,
            skip: crate::world::spatial::SurfaceFlags,
        ) -> Option<crate::world::spatial::TriangleHit> {
            unreachable!(concat!(
                "SpatialWorld::section_segment_hit is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn init_zone_bounds(&mut self) {
            unreachable!(concat!(
                "SpatialWorld::init_zone_bounds is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn free_zone_bounds(&mut self) {
            unreachable!(concat!(
                "SpatialWorld::free_zone_bounds is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn register_cube_zones(&mut self) {
            unreachable!(concat!(
                "SpatialWorld::register_cube_zones is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn spawn_placed_actors(&mut self) {
            unreachable!(concat!(
                "SpatialWorld::spawn_placed_actors is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn finish_cube_setup(&mut self) {
            unreachable!(concat!(
                "SpatialWorld::finish_cube_setup is not called by ",
                $who
            ))
        }
    };
}

macro_rules! unreached_player_world {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn player_point(&mut self, point: i32) -> bt_core::math::vec3::Vec3 {
            unreachable!(concat!("PlayerWorld::player_point is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn slot_count(&mut self) -> i32 {
            unreachable!(concat!("PlayerWorld::slot_count is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn is_present(&mut self, slot: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!("PlayerWorld::is_present is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn hit_sphere_count(&mut self, slot: crate::actors::player::PlayerSlot) -> i32 {
            unreachable!(concat!(
                "PlayerWorld::hit_sphere_count is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn hit_sphere(
            &mut self,
            slot: crate::actors::player::PlayerSlot,
            index: i32,
        ) -> (bt_core::math::vec3::Vec3, f32) {
            unreachable!(concat!("PlayerWorld::hit_sphere is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn main_player_hit_sphere(&mut self) -> (bt_core::math::vec3::Vec3, f32) {
            unreachable!(concat!(
                "PlayerWorld::main_player_hit_sphere is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn anchor_position(
            &mut self,
            slot: crate::actors::player::PlayerSlot,
            anchor: i32,
        ) -> bt_core::math::vec3::Vec3 {
            unreachable!(concat!(
                "PlayerWorld::anchor_position is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn has_transformation_in(
            &mut self,
            slot: crate::actors::player::PlayerSlot,
            transformations: u32,
        ) -> bool {
            unreachable!(concat!(
                "PlayerWorld::has_transformation_in is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn add_aim_offset(
            &mut self,
            slot: crate::actors::player::PlayerSlot,
            point: &mut bt_core::math::vec3::Vec3,
        ) -> f32 {
            unreachable!(concat!(
                "PlayerWorld::add_aim_offset is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn can_interact(&mut self, slot: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!("PlayerWorld::can_interact is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn can_talk(
            &mut self,
            slot: crate::actors::player::PlayerSlot,
            transformations: u32,
            classes: u32,
        ) -> bool {
            unreachable!(concat!("PlayerWorld::can_talk is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn can_talk_on_button(
            &mut self,
            slot: crate::actors::player::PlayerSlot,
            transformations: u32,
            classes: u32,
        ) -> i32 {
            unreachable!(concat!(
                "PlayerWorld::can_talk_on_button is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn yaw_of(&mut self, slot: crate::actors::player::PlayerSlot) -> f32 {
            unreachable!(concat!("PlayerWorld::yaw_of is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn cancel_talk(&mut self, slot: crate::actors::player::PlayerSlot) {
            unreachable!(concat!("PlayerWorld::cancel_talk is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn attack_on(
            &mut self,
            slot: crate::actors::player::PlayerSlot,
            target: crate::actors::framework::markers::MarkerId,
        ) -> i32 {
            unreachable!(concat!("PlayerWorld::attack_on is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn standing_on(
            &mut self,
            slot: crate::actors::player::PlayerSlot,
        ) -> Option<crate::actors::framework::markers::MarkerId> {
            unreachable!(concat!("PlayerWorld::standing_on is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn set_control_lock(&mut self, slot: crate::actors::player::PlayerSlot, mode: i32) {
            unreachable!(concat!(
                "PlayerWorld::set_control_lock is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_control_lock_with(
            &mut self,
            slot: crate::actors::player::PlayerSlot,
            mode: i32,
            argument: i32,
        ) {
            unreachable!(concat!(
                "PlayerWorld::set_control_lock_with is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn force_state(&mut self, slot: crate::actors::player::PlayerSlot, state: i32) {
            unreachable!(concat!("PlayerWorld::force_state is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn place(
            &mut self,
            slot: crate::actors::player::PlayerSlot,
            position: &bt_core::math::vec3::Vec3,
        ) {
            unreachable!(concat!("PlayerWorld::place is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn set_rotation(
            &mut self,
            slot: crate::actors::player::PlayerSlot,
            rotation: &bt_core::math::vec3::Vec3,
        ) {
            unreachable!(concat!("PlayerWorld::set_rotation is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn move_to(
            &mut self,
            slot: crate::actors::player::PlayerSlot,
            position: &bt_core::math::vec3::Vec3,
        ) {
            unreachable!(concat!("PlayerWorld::move_to is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn camera_of(
            &mut self,
            slot: crate::actors::player::PlayerSlot,
        ) -> Option<crate::subsystems::camera::CameraRef> {
            unreachable!(concat!("PlayerWorld::camera_of is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn eggs_have_owners(&mut self) -> bool {
            unreachable!(concat!(
                "PlayerWorld::eggs_have_owners is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn egg_owner(
            &mut self,
            egg: crate::actors::framework::markers::MarkerId,
        ) -> crate::actors::player::PlayerSlot {
            unreachable!(concat!("PlayerWorld::egg_owner is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn offers_item(
            &mut self,
            position: &bt_core::math::vec3::Vec3,
            radius: f32,
            item: i32,
            receiver: crate::actors::framework::markers::MarkerId,
        ) -> bool {
            unreachable!(concat!("PlayerWorld::offers_item is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn held_item(&mut self) -> i32 {
            unreachable!(concat!("PlayerWorld::held_item is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn held_item_marker(&mut self) -> Option<crate::actors::framework::markers::MarkerId> {
            unreachable!(concat!(
                "PlayerWorld::held_item_marker is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn held_item_ready(&mut self) -> bool {
            unreachable!(concat!(
                "PlayerWorld::held_item_ready is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn hand_over_to(&mut self, position: &bt_core::math::vec3::Vec3) {
            unreachable!(concat!("PlayerWorld::hand_over_to is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn set_input_frozen(&mut self, frozen: bool) {
            unreachable!(concat!(
                "PlayerWorld::set_input_frozen is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn init_taxi_pack(&mut self) {
            unreachable!(concat!(
                "PlayerWorld::init_taxi_pack is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn free_taxi_pack(&mut self) {
            unreachable!(concat!(
                "PlayerWorld::free_taxi_pack is not called by ",
                $who
            ))
        }
    };
}
