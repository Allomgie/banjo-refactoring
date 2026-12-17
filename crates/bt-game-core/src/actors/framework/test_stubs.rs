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

        #[allow(unused_variables)]
        fn frame_throttle_mut(&mut self) -> &mut bt_core::time::FrameThrottle {
            unreachable!(concat!(
                "EngineWorld::frame_throttle_mut is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn frame_pacing_mut(&mut self) -> &mut bt_core::time::FramePacing {
            unreachable!(concat!(
                "EngineWorld::frame_pacing_mut is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn age_pose_buffers(&mut self) {
            unreachable!(concat!(
                "EngineWorld::age_pose_buffers is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn release_pose_buffers(&mut self) {
            unreachable!(concat!(
                "EngineWorld::release_pose_buffers is not called by ",
                $who
            ))
        }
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
        ) -> crate::subsystems::paths::PathId {
            unreachable!(concat!(
                "PathWorld::find_path_through is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn find_path_at(
            &mut self,
            position: &bt_core::math::vec3::IntVec3,
        ) -> crate::subsystems::paths::PathId {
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
            path: crate::subsystems::paths::PathId,
            parameter: f32,
        ) {
            unreachable!(concat!(
                "PathWorld::set_follower_path is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn path_parameter(
            &mut self,
            path: crate::subsystems::paths::PathId,
            point: &bt_core::math::vec3::Vec3,
        ) -> f32 {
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

/// The unreached `SpatialWorld` methods but the two of the cube props'
/// ranges (`prop_range`, `prop_range_mut`): a test world gives those itself
/// (the framework's cube props are real since step bridge-B3 of wave 4a).
#[allow(unused_macros)]
macro_rules! unreached_spatial_world_rest_but_props_with_id_grid {
    ($who:literal) => {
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

        unreached_spatial_extras_but_props_with_id_grid!($who);
    };
}

#[allow(unused_macros)]
macro_rules! unreached_spatial_world_rest_but_props_with_id_geo {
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

        unreached_spatial_extras_but_props_with_id_geo!($who);
    };
}

#[allow(unused_macros)]
macro_rules! unreached_spatial_world_rest_but_props_with_id_zone {
    ($who:literal) => {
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

        unreached_spatial_extras_but_props_with_id_zone!($who);
    };
}

#[allow(unused_macros)]
macro_rules! unreached_spatial_world_rest_grid {
    ($who:literal) => {
        unreached_props_with_id_grid!($who);

        unreached_spatial_world_rest_but_props_with_id_grid!($who);
    };
}

#[allow(unused_macros)]
macro_rules! unreached_spatial_world_rest_geo {
    ($who:literal) => {
        unreached_props_with_id_geo!($who);

        unreached_spatial_world_rest_but_props_with_id_geo!($who);
    };
}

#[allow(unused_macros)]
macro_rules! unreached_spatial_world_rest_zone {
    ($who:literal) => {
        unreached_props_with_id_zone!($who);

        unreached_spatial_world_rest_but_props_with_id_zone!($who);
    };
}

#[allow(unused_macros)]
macro_rules! unreached_spatial_world_but_props_with_id_grid {
    ($who:literal) => {
        unreached_spatial_world_rest_but_props_with_id_grid!($who);

        unreached_zone_methods_grid!($who);
    };
}

#[allow(unused_macros)]
macro_rules! unreached_spatial_world_but_props_with_id_geo {
    ($who:literal) => {
        unreached_spatial_world_rest_but_props_with_id_geo!($who);

        unreached_zone_methods_geo!($who);
    };
}

#[allow(unused_macros)]
macro_rules! unreached_spatial_world_but_props_with_id_zone {
    ($who:literal) => {
        unreached_spatial_world_rest_but_props_with_id_zone!($who);

        unreached_zone_methods_zone!($who);
    };
}

#[allow(unused_macros)]
macro_rules! unreached_spatial_world_grid {
    ($who:literal) => {
        unreached_spatial_world_rest_grid!($who);

        unreached_zone_methods_grid!($who);
    };
}

#[allow(unused_macros)]
macro_rules! unreached_spatial_world_geo {
    ($who:literal) => {
        unreached_spatial_world_rest_geo!($who);

        unreached_zone_methods_geo!($who);
    };
}

#[allow(unused_macros)]
macro_rules! unreached_spatial_world_zone {
    ($who:literal) => {
        unreached_spatial_world_rest_zone!($who);

        unreached_zone_methods_zone!($who);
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
        #[allow(unused_variables)]
        fn hit_volumes(
            &self,
            model: crate::actors::framework::world::AssetRef,
        ) -> crate::subsystems::collision::hit_volumes::ModelHitVolumes {
            unreachable!(concat!("ModelWorld::hit_volumes is not called by ", $who))
        }
    };
}

#[allow(unused_macros)]
macro_rules! unreached_props_with_id_grid {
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
    };
}

#[allow(unused_macros)]
macro_rules! unreached_props_with_id_geo {
    ($who:literal) => {};
}

#[allow(unused_macros)]
macro_rules! unreached_props_with_id_zone {
    ($who:literal) => {};
}

#[allow(unused_macros)]
macro_rules! unreached_spatial_extras_rest_grid {
    ($who:literal) => {
        unreached_props_with_id_grid!($who);

        unreached_spatial_extras_but_props_with_id_grid!($who);
    };
}

#[allow(unused_macros)]
macro_rules! unreached_spatial_extras_rest_geo {
    ($who:literal) => {
        unreached_props_with_id_geo!($who);

        unreached_spatial_extras_but_props_with_id_geo!($who);
    };
}

#[allow(unused_macros)]
macro_rules! unreached_spatial_extras_rest_zone {
    ($who:literal) => {
        unreached_props_with_id_zone!($who);

        unreached_spatial_extras_but_props_with_id_zone!($who);
    };
}

#[allow(unused_macros)]
macro_rules! unreached_spatial_extras_but_props_with_id_grid {
    ($who:literal) => {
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
    };
}

#[allow(unused_macros)]
macro_rules! unreached_spatial_extras_but_props_with_id_geo {
    ($who:literal) => {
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
    };
}

#[allow(unused_macros)]
macro_rules! unreached_spatial_extras_but_props_with_id_zone {
    ($who:literal) => {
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
    };
}

/// The zone and cube set-up methods of `SpatialWorld` (the map's start and end).
#[allow(unused_macros)]
macro_rules! unreached_zone_methods_grid {
    ($who:literal) => {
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

#[allow(unused_macros)]
macro_rules! unreached_zone_methods_geo {
    ($who:literal) => {};
}

#[allow(unused_macros)]
macro_rules! unreached_zone_methods_zone {
    ($who:literal) => {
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
    };
}

#[allow(unused_macros)]
macro_rules! unreached_spatial_extras_grid {
    ($who:literal) => {
        unreached_spatial_extras_rest_grid!($who);

        unreached_zone_methods_grid!($who);
    };
}

#[allow(unused_macros)]
macro_rules! unreached_spatial_extras_geo {
    ($who:literal) => {
        unreached_spatial_extras_rest_geo!($who);

        unreached_zone_methods_geo!($who);
    };
}

#[allow(unused_macros)]
macro_rules! unreached_spatial_extras_zone {
    ($who:literal) => {
        unreached_spatial_extras_rest_zone!($who);

        unreached_zone_methods_zone!($who);
    };
}

/// The part of `unreached_player_rest` that moved to `PartyWorld` (4c K0-D: the split of `PlayerWorld`, INTERFACE §5.2.3).
#[allow(unused_macros)]
macro_rules! unreached_player_rest__party_world {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn slot_count(&mut self) -> i32 {
            unreachable!(concat!("PartyWorld::slot_count is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn velocity_of(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> bt_core::math::vec3::Vec3 {
            unreachable!(concat!("PartyWorld::velocity_of is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn is_controlled(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!("PartyWorld::is_controlled is not called by ", $who))
        }
    };
}

#[allow(unused_macros)]
macro_rules! unreached_player_rest {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn main_player_anchor(
            &mut self,
            anchor: crate::actors::player::AnchorId,
        ) -> bt_core::math::vec3::Vec3 {
            unreachable!(concat!(
                "PlayerWorld::main_player_anchor is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn is_present(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!("PlayerWorld::is_present is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn hit_sphere_count(&mut self, player: crate::actors::player::PlayerSlot) -> i32 {
            unreachable!(concat!(
                "PlayerWorld::hit_sphere_count is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn hit_sphere(
            &mut self,
            player: crate::actors::player::PlayerSlot,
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
            player: crate::actors::player::PlayerSlot,
            anchor: crate::actors::player::AnchorId,
        ) -> bt_core::math::vec3::Vec3 {
            unreachable!(concat!(
                "PlayerWorld::anchor_position is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn has_transformation_in(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            transformations: crate::actors::player::TransformationMask,
        ) -> bool {
            unreachable!(concat!(
                "PlayerWorld::has_transformation_in is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn add_aim_offset(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            point: &mut bt_core::math::vec3::Vec3,
        ) -> f32 {
            unreachable!(concat!(
                "PlayerWorld::add_aim_offset is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn can_interact(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!("PlayerWorld::can_interact is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn can_talk(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            transformations: crate::actors::player::TransformationMask,
            classes: u32,
        ) -> bool {
            unreachable!(concat!("PlayerWorld::can_talk is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn can_talk_on_button(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            transformations: crate::actors::player::TransformationMask,
            classes: u32,
        ) -> bool {
            unreachable!(concat!(
                "PlayerWorld::can_talk_on_button is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn yaw_of(&mut self, player: crate::actors::player::PlayerSlot) -> f32 {
            unreachable!(concat!("PlayerWorld::yaw_of is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn cancel_talk(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!("PlayerWorld::cancel_talk is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn attack_on(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            target: Option<crate::actors::framework::markers::MarkerId>,
        ) -> crate::actors::player::AttackKind {
            unreachable!(concat!("PlayerWorld::attack_on is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn standing_on(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> Option<crate::actors::framework::markers::MarkerId> {
            unreachable!(concat!("PlayerWorld::standing_on is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn set_control_lock(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            lock: crate::actors::player::ControlLock,
        ) {
            unreachable!(concat!(
                "PlayerWorld::set_control_lock is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_control_lock_at(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            lock: crate::actors::player::ControlLock,
            target: Option<&bt_core::math::vec3::Vec3>,
        ) {
            unreachable!(concat!(
                "PlayerWorld::set_control_lock_at is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn place(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            position: &bt_core::math::vec3::Vec3,
        ) {
            unreachable!(concat!("PlayerWorld::place is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn set_rotation(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            rotation: &bt_core::math::vec3::Vec3,
        ) {
            unreachable!(concat!("PlayerWorld::set_rotation is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn move_to(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            position: &bt_core::math::vec3::Vec3,
        ) {
            unreachable!(concat!("PlayerWorld::move_to is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn camera_of(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> Option<crate::subsystems::camera::CameraRef> {
            unreachable!(concat!("PlayerWorld::camera_of is not called by ", $who))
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
        fn aim_offset(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> (bt_core::math::vec3::Vec3, f32) {
            unreachable!(concat!("PlayerWorld::aim_offset is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn pitch_of(&mut self, player: crate::actors::player::PlayerSlot) -> f32 {
            unreachable!(concat!("PlayerWorld::pitch_of is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn stick_angle_of(&mut self, player: crate::actors::player::PlayerSlot) -> f32 {
            unreachable!(concat!(
                "PlayerWorld::stick_angle_of is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn stick_distance_of(&mut self, player: crate::actors::player::PlayerSlot) -> f32 {
            unreachable!(concat!(
                "PlayerWorld::stick_distance_of is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn control_lock_of(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> crate::actors::player::ControlLock {
            unreachable!(concat!(
                "PlayerWorld::control_lock_of is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn ideal_yaw_of(&mut self, player: crate::actors::player::PlayerSlot) -> f32 {
            unreachable!(concat!("PlayerWorld::ideal_yaw_of is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn climb_bottom_of(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> bt_core::math::vec3::Vec3 {
            unreachable!(concat!(
                "PlayerWorld::climb_bottom_of is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn model_to_world(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            vector: &bt_core::math::vec3::Vec3,
        ) -> bt_core::math::vec3::Vec3 {
            unreachable!(concat!(
                "PlayerWorld::model_to_world is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn player_facing_of(
            &mut self,
            slot: crate::actors::player::PlayerSlot,
        ) -> bt_core::math::vec3::Vec3 {
            unreachable!(concat!(
                "PlayerWorld::player_facing_of is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn is_drawn(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!("PlayerWorld::is_drawn is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn model_shown_in_own_view(&mut self, player: crate::actors::player::PlayerSlot) -> i32 {
            unreachable!(concat!(
                "PlayerWorld::model_shown_in_own_view is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn player_camera_blocks(
            &mut self,
            slot: crate::actors::player::PlayerSlot,
        ) -> (
            crate::subsystems::camera::region_tracker::RegionTracker,
            crate::subsystems::camera::player_control::PlayerCameraControl,
        ) {
            unreachable!(concat!(
                "PlayerWorld::player_camera_blocks is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn store_player_camera_control(
            &mut self,
            slot: crate::actors::player::PlayerSlot,
            control: crate::subsystems::camera::player_control::PlayerCameraControl,
        ) {
            unreachable!(concat!(
                "PlayerWorld::store_player_camera_control is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn water_byte_of(&mut self, player: crate::actors::player::PlayerSlot) -> u8 {
            unreachable!(concat!(
                "PlayerWorld::water_byte_of is not called by ",
                $who
            ))
        }
    };
}

/// The part of `unreached_player_rest` that moved to `PlayerInputWorld` (4c K0-D: the split of `PlayerWorld`, INTERFACE §5.2.3).
#[allow(unused_macros)]
macro_rules! unreached_player_rest__player_input_world {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn holds_r(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!("PlayerInputWorld::holds_r is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn wants(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            intent: crate::actors::player::input::Intent,
        ) -> bool {
            unreachable!(concat!("PlayerInputWorld::wants is not called by ", $who))
        }
    };
}

/// The part of `unreached_player_rest` that moved to `LifecycleWorld` (4c K0-D: the split of `PlayerWorld`, INTERFACE §5.2.3).
#[allow(unused_macros)]
macro_rules! unreached_player_rest__lifecycle_world {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn size_factor(&mut self, player: crate::actors::player::PlayerSlot) -> f32 {
            unreachable!(concat!(
                "LifecycleWorld::size_factor is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn movement_class(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> crate::actors::player::MovementClass {
            unreachable!(concat!(
                "LifecycleWorld::movement_class is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn medium_class(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> crate::actors::player::MediumClass {
            unreachable!(concat!(
                "LifecycleWorld::medium_class is not called by ",
                $who
            ))
        }
    };
}

/// The part of `unreached_player_rest` that moved to `StateMachineWorld` (4c K0-D: the split of `PlayerWorld`, INTERFACE §5.2.3).
#[allow(unused_macros)]
macro_rules! unreached_player_rest__state_machine_world {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn force_state(&mut self, player: crate::actors::player::PlayerSlot, way: i32) {
            unreachable!(concat!(
                "StateMachineWorld::force_state is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn current_state(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> crate::actors::player::PlayerStateId {
            unreachable!(concat!(
                "StateMachineWorld::current_state is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn state_has(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            state: crate::actors::player::PlayerStateId,
            traits: crate::actors::player::StateTraits,
        ) -> bool {
            unreachable!(concat!(
                "StateMachineWorld::state_has is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn step_timer(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            timer: crate::actors::player::StepTimerId,
        ) -> f32 {
            unreachable!(concat!(
                "StateMachineWorld::step_timer is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_step_timer(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            timer: crate::actors::player::StepTimerId,
            value: f32,
        ) {
            unreachable!(concat!(
                "StateMachineWorld::set_step_timer is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn decrement_step_timer(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            timer: crate::actors::player::StepTimerId,
        ) {
            unreachable!(concat!(
                "StateMachineWorld::decrement_step_timer is not called by ",
                $who
            ))
        }
    };
}

/// The part of `unreached_player_rest` that moved to `MovementWorld` (4c K0-D: the split of `PlayerWorld`, INTERFACE §5.2.3).
#[allow(unused_macros)]
macro_rules! unreached_player_rest__movement_world {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn turn_mode(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> crate::actors::player::TurnMode {
            unreachable!(concat!("MovementWorld::turn_mode is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn physics_mode(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> crate::actors::player::PlayerPhysicsMode {
            unreachable!(concat!(
                "MovementWorld::physics_mode is not called by ",
                $who
            ))
        }
    };
}

/// The part of `unreached_player_rest` that moved to `AppearanceWorld` (4c K0-D: the split of `PlayerWorld`, INTERFACE §5.2.3).
#[allow(unused_macros)]
macro_rules! unreached_player_rest__appearance_world {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn set_appearance_camera_switch(
            &mut self,
            slot: crate::actors::player::PlayerSlot,
            on: bool,
        ) {
            unreachable!(concat!(
                "AppearanceWorld::set_appearance_camera_switch is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn appearance_heading(&mut self, slot: crate::actors::player::PlayerSlot) -> Option<f32> {
            unreachable!(concat!(
                "AppearanceWorld::appearance_heading is not called by ",
                $who
            ))
        }
    };
}

/// The part of `unreached_player_rest` that moved to `PlayerEffectsWorld` (4c K0-D: the split of `PlayerWorld`, INTERFACE §5.2.3).
#[allow(unused_macros)]
macro_rules! unreached_player_rest__player_effects_world {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn play_sound(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            sound: i32,
            pitch: f32,
            volume: i32,
        ) {
            unreachable!(concat!(
                "PlayerEffectsWorld::play_sound is not called by ",
                $who
            ))
        }
    };
}

/// The part of `unreached_player_rest` that moved to `AbilitiesWorld` (4c K0-D: the split of `PlayerWorld`, INTERFACE §5.2.3).
#[allow(unused_macros)]
macro_rules! unreached_player_rest__abilities_world {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn is_egg(&mut self, marker: crate::actors::framework::markers::MarkerId) -> bool {
            unreachable!(concat!("AbilitiesWorld::is_egg is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn egg_owner(
            &mut self,
            egg: crate::actors::framework::markers::MarkerId,
        ) -> crate::actors::player::PlayerSlot {
            unreachable!(concat!("AbilitiesWorld::egg_owner is not called by ", $who))
        }
    };
}

/// The taxi pack methods of `PlayerWorld` (the map's start and end).
#[allow(unused_macros)]
macro_rules! unreached_taxi_pack {
    ($who:literal) => {};
}

/// The part of `unreached_taxi_pack` that moved to `AbilitiesWorld` (4c K0-D: the split of `PlayerWorld`, INTERFACE §5.2.3).
#[allow(unused_macros)]
macro_rules! unreached_taxi_pack__abilities_world {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn init_taxi_pack(&mut self) {
            unreachable!(concat!(
                "AbilitiesWorld::init_taxi_pack is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn free_taxi_pack(&mut self) {
            unreachable!(concat!(
                "AbilitiesWorld::free_taxi_pack is not called by ",
                $who
            ))
        }
    };
}

/// The part of `unreached_player_health_but_change_health` that moved to `PartyWorld` (4c K0-D: the split of `PlayerWorld`, INTERFACE §5.2.3).
#[allow(unused_macros)]
macro_rules! unreached_player_health_but_change_health__party_world {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn party_swapped_on_entry(&mut self) -> bool {
            unreachable!(concat!(
                "PartyWorld::party_swapped_on_entry is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn swap_running(&mut self) -> bool {
            unreachable!(concat!("PartyWorld::swap_running is not called by ", $who))
        }
    };
}

/// The health and party methods of `PlayerWorld` that `subsystems::ui` added
/// (D-4b-5).
#[allow(unused_macros)]
macro_rules! unreached_player_health_but_change_health {
    ($who:literal) => {};
}

/// The part of `unreached_player_health_but_change_health` that moved to `VitalsWorld` (4c K0-D: the split of `PlayerWorld`, INTERFACE §5.2.3).
#[allow(unused_macros)]
macro_rules! unreached_player_health_but_change_health__vitals_world {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn health_of(&mut self, transformation: crate::actors::player::TransformationId) -> u8 {
            unreachable!(concat!("VitalsWorld::health_of is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn max_health_of(&mut self, transformation: crate::actors::player::TransformationId) -> u8 {
            unreachable!(concat!(
                "VitalsWorld::max_health_of is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn refill_health_on_change(
            &mut self,
            from: crate::actors::player::TransformationId,
            to: crate::actors::player::TransformationId,
        ) {
            unreachable!(concat!(
                "VitalsWorld::refill_health_on_change is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn init_health(&mut self) {
            unreachable!(concat!("VitalsWorld::init_health is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn health_hud_icon(
            &mut self,
            transformation: crate::actors::player::TransformationId,
        ) -> u8 {
            unreachable!(concat!(
                "VitalsWorld::health_hud_icon is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn show_air_meter(&mut self, show: bool) {
            unreachable!(concat!(
                "VitalsWorld::show_air_meter is not called by ",
                $who
            ))
        }
    };
}

/// The part of `unreached_player_health_but_change_health` that moved to `LifecycleWorld` (4c K0-D: the split of `PlayerWorld`, INTERFACE §5.2.3).
#[allow(unused_macros)]
macro_rules! unreached_player_health_but_change_health__lifecycle_world {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn starting_transformation(&mut self) -> crate::actors::player::TransformationId {
            unreachable!(concat!(
                "LifecycleWorld::starting_transformation is not called by ",
                $who
            ))
        }
    };
}

/// `PlayerWorld::change_health`, added by wave 4b's step `rest_cheats` (D-4b-5).
#[allow(unused_macros)]
macro_rules! unreached_player_change_health {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn change_health(&mut self, player: crate::actors::player::PlayerSlot, delta: i32) {
            unreachable!(concat!(
                "PlayerWorld::change_health is not called by ",
                $who
            ))
        }
    };
}

/// The part of `unreached_player_health` that moved to `PartyWorld` (4c K0-D: the split of `PlayerWorld`, INTERFACE §5.2.3).
#[allow(unused_macros)]
macro_rules! unreached_player_health__party_world {
    ($who:literal) => {
        unreached_player_health_but_change_health__party_world!($who);
    };
}

/// The health and party methods of `PlayerWorld`, `change_health` included.
#[allow(unused_macros)]
macro_rules! unreached_player_health {
    ($who:literal) => {
        unreached_player_health_but_change_health!($who);
        unreached_player_change_health!($who);
    };
}

/// The part of `unreached_player_health` that moved to `VitalsWorld` (4c K0-D: the split of `PlayerWorld`, INTERFACE §5.2.3).
#[allow(unused_macros)]
macro_rules! unreached_player_health__vitals_world {
    ($who:literal) => {
        unreached_player_health_but_change_health__vitals_world!($who);
    };
}

/// The part of `unreached_player_health` that moved to `LifecycleWorld` (4c K0-D: the split of `PlayerWorld`, INTERFACE §5.2.3).
#[allow(unused_macros)]
macro_rules! unreached_player_health__lifecycle_world {
    ($who:literal) => {
        unreached_player_health_but_change_health__lifecycle_world!($who);
    };
}
/// The `PlayerWorld` methods that wave 4b's step `rest_dialog_b` added
/// (D-4b-5: the player's dialog hooks).
#[allow(unused_macros)]
macro_rules! unreached_player_dialog {
    ($who:literal) => {};
}

/// The part of `unreached_player_dialog` that moved to `StateMachineWorld` (4c K0-D: the split of `PlayerWorld`, INTERFACE §5.2.3).
#[allow(unused_macros)]
macro_rules! unreached_player_dialog__state_machine_world {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn set_dialog_value_a(&mut self, slot: crate::actors::player::PlayerSlot, value: i32) {
            unreachable!(concat!(
                "StateMachineWorld::set_dialog_value_a is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_dialog_value_b(&mut self, slot: crate::actors::player::PlayerSlot, value: i32) {
            unreachable!(concat!(
                "StateMachineWorld::set_dialog_value_b is not called by ",
                $who
            ))
        }
    };
}

/// The part of `unreached_player_dialog` that moved to `PlayerCollisionWorld` (4c K0-D: the split of `PlayerWorld`, INTERFACE §5.2.3).
#[allow(unused_macros)]
macro_rules! unreached_player_dialog__player_collision_world {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn player_marker(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> Option<crate::actors::framework::markers::MarkerId> {
            unreachable!(concat!(
                "PlayerCollisionWorld::player_marker is not called by ",
                $who
            ))
        }
    };
}

/// The part of `unreached_player_volumes_but_dialog` that moved to `PartyWorld` (4c K0-D: the split of `PlayerWorld`, INTERFACE §5.2.3).
#[allow(unused_macros)]
macro_rules! unreached_player_volumes_but_dialog__party_world {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn next_position_of(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> bt_core::math::vec3::Vec3 {
            unreachable!(concat!(
                "PartyWorld::next_position_of is not called by ",
                $who
            ))
        }
    };
}

/// The `PlayerWorld` methods that wave 4b's step `rest_collision_volumes` added
/// (D-4b-5: the push-outs and the line of sight).
#[allow(unused_macros)]
macro_rules! unreached_player_volumes_but_dialog {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn state_lacks_trait_200000(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::state_lacks_trait_200000 is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn first_hit_sphere(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> (bt_core::math::vec3::Vec3, f32) {
            unreachable!(concat!(
                "PlayerWorld::first_hit_sphere is not called by ",
                $who
            ))
        }
    };
}

/// The part of `unreached_player_volumes_but_dialog` that moved to `LifecycleWorld` (4c K0-D: the split of `PlayerWorld`, INTERFACE §5.2.3).
#[allow(unused_macros)]
macro_rules! unreached_player_volumes_but_dialog__lifecycle_world {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn extent_box(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> (bt_core::math::vec3::Vec3, bt_core::math::vec3::Vec3) {
            unreachable!(concat!(
                "LifecycleWorld::extent_box is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn extent(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> crate::actors::player::PlayerExtent {
            unreachable!(concat!("LifecycleWorld::extent is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn sphere_extent(&mut self, player: crate::actors::player::PlayerSlot) -> (f32, f32) {
            unreachable!(concat!(
                "LifecycleWorld::sphere_extent is not called by ",
                $who
            ))
        }
    };
}

/// The `PlayerWorld` methods that wave 4b's step `rest_physics` added (D-4b-5:
/// the pushes of the players out of an actor and the interrupt test of the
/// sphere push); part of the gates' group, so that every world that has one
/// has the other.
#[allow(unused_macros)]
macro_rules! unreached_player_push_outs {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn push_out_of_cylinder(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            centre: &bt_core::math::vec3::Vec3,
            top: f32,
            bottom: f32,
            radius: f32,
        ) -> bool {
            unreachable!(concat!(
                "PlayerWorld::push_out_of_cylinder is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn push_out_of_sphere(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            centre: &bt_core::math::vec3::Vec3,
            height: f32,
            radius: f32,
        ) -> bool {
            unreachable!(concat!(
                "PlayerWorld::push_out_of_sphere is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn push_main_player_out_of_sphere(
            &mut self,
            centre: &bt_core::math::vec3::Vec3,
            height: f32,
            radius: f32,
        ) -> bool {
            unreachable!(concat!(
                "PlayerWorld::push_main_player_out_of_sphere is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn can_be_interrupted(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::can_be_interrupted is not called by ",
                $who
            ))
        }
    };
}

/// The `PlayerWorld` methods that wave 4b's step `rest_timers` added (D-4b-5:
/// the three conditions the timers' gates test).
#[allow(unused_macros)]
macro_rules! unreached_player_gates {
    ($who:literal) => {
        unreached_player_push_outs!($who);
        #[allow(unused_variables)]
        fn is_locked(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!("PlayerWorld::is_locked is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn input_frozen(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!("PlayerWorld::input_frozen is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn is_walking_as_drone(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::is_walking_as_drone is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn collision_point(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> (bt_core::math::vec3::Vec3, f32) {
            unreachable!(concat!(
                "PlayerWorld::collision_point is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn is_not_drone(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!("PlayerWorld::is_not_drone is not called by ", $who))
        }
    };
}
/// The part of `unreached_player_volumes` that moved to `PartyWorld` (4c K0-D: the split of `PlayerWorld`, INTERFACE §5.2.3).
#[allow(unused_macros)]
macro_rules! unreached_player_volumes__party_world {
    ($who:literal) => {
        unreached_player_volumes_but_dialog__party_world!($who);
    };
}

#[allow(unused_macros)]
macro_rules! unreached_player_volumes {
    ($who:literal) => {
        unreached_player_volumes_but_dialog!($who);
        unreached_player_dialog!($who);
    };
}

/// The part of `unreached_player_volumes` that moved to `LifecycleWorld` (4c K0-D: the split of `PlayerWorld`, INTERFACE §5.2.3).
#[allow(unused_macros)]
macro_rules! unreached_player_volumes__lifecycle_world {
    ($who:literal) => {
        unreached_player_volumes_but_dialog__lifecycle_world!($who);
    };
}

/// The part of `unreached_player_volumes` that moved to `StateMachineWorld` (4c K0-D: the split of `PlayerWorld`, INTERFACE §5.2.3).
#[allow(unused_macros)]
macro_rules! unreached_player_volumes__state_machine_world {
    ($who:literal) => {
        unreached_player_dialog__state_machine_world!($who);
    };
}

/// The part of `unreached_player_volumes` that moved to `PlayerCollisionWorld` (4c K0-D: the split of `PlayerWorld`, INTERFACE §5.2.3).
#[allow(unused_macros)]
macro_rules! unreached_player_volumes__player_collision_world {
    ($who:literal) => {
        unreached_player_dialog__player_collision_world!($who);
    };
}

/// The `PlayerWorld` method that wave 4b's step `rest_triggers` added (D-4b-5:
/// the touch trigger that interrupts a player).
#[allow(unused_macros)]
macro_rules! unreached_player_triggers {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn interrupt_58_at(
            &mut self,
            position: &bt_core::math::vec3::ShortVec3,
            marker: crate::actors::framework::markers::MarkerId,
        ) {
            unreachable!(concat!(
                "PlayerWorld::interrupt_58_at is not called by ",
                $who
            ))
        }
    };
}

/// The `PlayerWorld` methods that wave 4b's step `rest_camera_components`
/// added (D-4b-5: the two queries of the pitch's slope limit).
#[allow(unused_macros)]
macro_rules! unreached_player_slope {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn is_stable(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!("PlayerWorld::is_stable is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn floor_normal_of(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> bt_core::math::vec3::Vec3 {
            unreachable!(concat!(
                "PlayerWorld::floor_normal_of is not called by ",
                $who
            ))
        }
    };
}

/// The `PlayerWorld` method that wave 4b's step `rest_camera_views_a` added
/// (D-4b-5: the main player's camera, which the camera's facades ask for).
#[allow(unused_macros)]
macro_rules! unreached_player_main_camera {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn main_player_camera(&mut self) -> Option<crate::subsystems::camera::CameraRef> {
            unreachable!(concat!(
                "PlayerWorld::main_player_camera is not called by ",
                $who
            ))
        }
    };
}

/// The part of `unreached_player_world` that moved to `PartyWorld` (4c K0-D: the split of `PlayerWorld`, INTERFACE §5.2.3).
#[allow(unused_macros)]
macro_rules! unreached_player_world__party_world {
    ($who:literal) => {
        unreached_player_rest__party_world!($who);
        unreached_player_health__party_world!($who);
        unreached_player_volumes__party_world!($who);
    };
}

#[allow(unused_macros)]
macro_rules! unreached_player_world {
    ($who:literal) => {
        unreached_player_main_camera!($who);
        unreached_player_rest!($who);
        unreached_taxi_pack!($who);
        unreached_player_health!($who);
        unreached_player_volumes!($who);
        unreached_player_effects!($who);
        unreached_player_gates!($who);
        unreached_player_triggers!($who);
        unreached_player_slope!($who);
    };
}

/// The part of `unreached_player_world` that moved to `PlayerInputWorld` (4c K0-D: the split of `PlayerWorld`, INTERFACE §5.2.3).
#[allow(unused_macros)]
macro_rules! unreached_player_world__player_input_world {
    ($who:literal) => {
        unreached_player_rest__player_input_world!($who);
    };
}

/// The part of `unreached_player_world` that moved to `VitalsWorld` (4c K0-D: the split of `PlayerWorld`, INTERFACE §5.2.3).
#[allow(unused_macros)]
macro_rules! unreached_player_world__vitals_world {
    ($who:literal) => {
        unreached_player_health__vitals_world!($who);
    };
}

/// The part of `unreached_player_world` that moved to `LifecycleWorld` (4c K0-D: the split of `PlayerWorld`, INTERFACE §5.2.3).
#[allow(unused_macros)]
macro_rules! unreached_player_world__lifecycle_world {
    ($who:literal) => {
        unreached_player_rest__lifecycle_world!($who);
        unreached_player_health__lifecycle_world!($who);
        unreached_player_volumes__lifecycle_world!($who);
    };
}

/// The part of `unreached_player_world` that moved to `StateMachineWorld` (4c K0-D: the split of `PlayerWorld`, INTERFACE §5.2.3).
#[allow(unused_macros)]
macro_rules! unreached_player_world__state_machine_world {
    ($who:literal) => {
        unreached_player_rest__state_machine_world!($who);
        unreached_player_volumes__state_machine_world!($who);
    };
}

/// The part of `unreached_player_world` that moved to `MovementWorld` (4c K0-D: the split of `PlayerWorld`, INTERFACE §5.2.3).
#[allow(unused_macros)]
macro_rules! unreached_player_world__movement_world {
    ($who:literal) => {
        unreached_player_rest__movement_world!($who);
        unreached_player_effects__movement_world!($who);
    };
}

/// The part of `unreached_player_world` that moved to `PlayerCollisionWorld` (4c K0-D: the split of `PlayerWorld`, INTERFACE §5.2.3).
#[allow(unused_macros)]
macro_rules! unreached_player_world__player_collision_world {
    ($who:literal) => {
        unreached_player_volumes__player_collision_world!($who);
        unreached_player_effects__player_collision_world!($who);
    };
}

/// The part of `unreached_player_world` that moved to `AppearanceWorld` (4c K0-D: the split of `PlayerWorld`, INTERFACE §5.2.3).
#[allow(unused_macros)]
macro_rules! unreached_player_world__appearance_world {
    ($who:literal) => {
        unreached_player_rest__appearance_world!($who);
        unreached_player_effects__appearance_world!($who);
    };
}

/// The part of `unreached_player_world` that moved to `PlayerEffectsWorld` (4c K0-D: the split of `PlayerWorld`, INTERFACE §5.2.3).
#[allow(unused_macros)]
macro_rules! unreached_player_world__player_effects_world {
    ($who:literal) => {
        unreached_player_rest__player_effects_world!($who);
    };
}

/// The part of `unreached_player_world` that moved to `AbilitiesWorld` (4c K0-D: the split of `PlayerWorld`, INTERFACE §5.2.3).
#[allow(unused_macros)]
macro_rules! unreached_player_world__abilities_world {
    ($who:literal) => {
        unreached_player_rest__abilities_world!($who);
        unreached_taxi_pack__abilities_world!($who);
    };
}

macro_rules! unreached_animation_traits {
    ($world:ty, $who:literal) => {
        impl bt_render::animation::PoseBuffers for $world {
            type Buffer = ();
            #[allow(unused_variables)]
            fn allocate_pose(&mut self) -> bt_render::animation::PoseHandle {
                unreachable!(concat!(
                    "PoseBuffers::allocate_pose is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn release_pose(&mut self, handle: bt_render::animation::PoseHandle) {
                unreachable!(concat!("PoseBuffers::release_pose is not called by ", $who))
            }
            #[allow(unused_variables)]
            fn pose_buffer(&mut self, handle: bt_render::animation::PoseHandle) -> Self::Buffer {
                unreachable!(concat!("PoseBuffers::pose_buffer is not called by ", $who))
            }
            #[allow(unused_variables)]
            fn reset_pose_to_identity(&mut self, pose: Self::Buffer) {
                unreachable!(concat!(
                    "PoseBuffers::reset_pose_to_identity is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn blend_poses(
                &mut self,
                destination: Self::Buffer,
                from: Self::Buffer,
                to: Self::Buffer,
                blend: f32,
            ) {
                unreachable!(concat!("PoseBuffers::blend_poses is not called by ", $who))
            }
        }
        impl bt_render::animation::AnimationEvaluator for $world {
            type Asset = ();
            #[allow(unused_variables)]
            fn animation_asset(&mut self, animation_id: i16) -> Self::Asset {
                unreachable!(concat!(
                    "AnimationEvaluator::animation_asset is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn evaluate_animation(
                &mut self,
                asset: Self::Asset,
                time: f32,
                use_span: bool,
                pose: Self::Buffer,
            ) {
                unreachable!(concat!(
                    "AnimationEvaluator::evaluate_animation is not called by ",
                    $who
                ))
            }
        }
        impl bt_render::animation::ControllerTiming for $world {
            #[allow(unused_variables)]
            fn frame_delta(&mut self) -> f32 {
                unreachable!(concat!(
                    "ControllerTiming::frame_delta is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn intro_sync_delta(&mut self) -> f32 {
                unreachable!(concat!(
                    "ControllerTiming::intro_sync_delta is not called by ",
                    $who
                ))
            }
        }
        impl crate::actors::framework::world::AnimationWorld for $world {
            #[allow(unused_variables)]
            fn animations(&self) -> &crate::actors::framework::animation::ActorAnimations<Self> {
                unreachable!(concat!(
                    "AnimationWorld::animations is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn animations_mut(
                &mut self,
            ) -> &mut crate::actors::framework::animation::ActorAnimations<Self> {
                unreachable!(concat!(
                    "AnimationWorld::animations_mut is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn actors_and_animations_mut(
                &mut self,
            ) -> (
                &mut crate::actors::framework::array::Actors,
                &mut crate::actors::framework::animation::ActorAnimations<Self>,
            ) {
                unreachable!(concat!(
                    "AnimationWorld::actors_and_animations_mut is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn animation_table(
                &self,
                table: crate::actors::framework::kind::AnimationTableRef,
            ) -> &[crate::actors::framework::animation::AnimationEntry] {
                unreachable!(concat!(
                    "AnimationWorld::animation_table is not called by ",
                    $who
                ))
            }
        }
    };
}

macro_rules! unreached_model_render_world {
    ($world:ty, $who:literal) => {
        impl crate::actors::framework::world::ModelRenderWorld for $world {
            #[allow(unused_variables)]
            fn set_env_alpha(&mut self, alpha: i32) {
                unreachable!(concat!(
                    "ModelRenderWorld::set_env_alpha is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn set_bone_matrix_variant(&mut self, pose: Self::Buffer) {
                unreachable!(concat!(
                    "ModelRenderWorld::set_bone_matrix_variant is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn set_draw_distance(&mut self, distance: f32) {
                unreachable!(concat!(
                    "ModelRenderWorld::set_draw_distance is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn set_frustum_test(&mut self, on: bool) {
                unreachable!(concat!(
                    "ModelRenderWorld::set_frustum_test is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn set_distance_fade(&mut self, on: bool) {
                unreachable!(concat!(
                    "ModelRenderWorld::set_distance_fade is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn set_pre_draw_hook(
                &mut self,
                hook: crate::actors::framework::kind::ActorHook<Self>,
                actor: crate::actors::framework::array::ActorIndex,
            ) {
                unreachable!(concat!(
                    "ModelRenderWorld::set_pre_draw_hook is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn set_player_pre_draw_hook(
                &mut self,
                hook: fn(&mut Self, crate::actors::player::PlayerSlot),
                player: crate::actors::player::PlayerSlot,
            ) {
                unreachable!(concat!(
                    "ModelRenderWorld::set_player_pre_draw_hook is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn set_skin_matrices(
                &mut self,
                matrices: Option<bt_render::camera::current::MatrixSlot>,
            ) {
                unreachable!(concat!(
                    "ModelRenderWorld::set_skin_matrices is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn set_packed_vertices_of(
                &mut self,
                instance: bt_render::model::vertex_instances::InstanceId,
            ) {
                unreachable!(concat!(
                    "ModelRenderWorld::set_packed_vertices_of is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn set_bone_matrices(
                &mut self,
                matrices: Option<crate::actors::framework::components::BoneMatricesId>,
            ) {
                unreachable!(concat!(
                    "ModelRenderWorld::set_bone_matrices is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn set_point_buffer(
                &mut self,
                points: Option<bt_render::model::settings::ModelPointsHandle>,
            ) {
                unreachable!(concat!(
                    "ModelRenderWorld::set_point_buffer is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn set_part_selector(&mut self, part: i32, value: i32) {
                unreachable!(concat!(
                    "ModelRenderWorld::set_part_selector is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn set_anim_texture_slot(&mut self, slot: u8) {
                unreachable!(concat!(
                    "ModelRenderWorld::set_anim_texture_slot is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn set_model_override(&mut self, model: u16, first_radius: f32, second_radius: f32) {
                unreachable!(concat!(
                    "ModelRenderWorld::set_model_override is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn set_vertex_block(
                &mut self,
                vertices: Option<crate::actors::framework::world::VertexBufferRef>,
            ) {
                unreachable!(concat!(
                    "ModelRenderWorld::set_vertex_block is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn set_render_mode(&mut self, mode: u32) {
                unreachable!(concat!(
                    "ModelRenderWorld::set_render_mode is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn clear_part_selectors(&mut self) {
                unreachable!(concat!(
                    "ModelRenderWorld::clear_part_selectors is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn set_zone_state(
                &mut self,
                zones: Option<crate::actors::framework::world::ZoneSetRef>,
            ) {
                unreachable!(concat!(
                    "ModelRenderWorld::set_zone_state is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn set_env_colour(&mut self, red: u8, green: u8, blue: u8, alpha: i32) {
                unreachable!(concat!(
                    "ModelRenderWorld::set_env_colour is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn set_texture_block(
                &mut self,
                textures: Option<crate::actors::framework::world::TextureBlockRef>,
            ) {
                unreachable!(concat!(
                    "ModelRenderWorld::set_texture_block is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn select_geometry_table(&mut self, table: bt_render::model::settings::GeometryTable) {
                unreachable!(concat!(
                    "ModelRenderWorld::select_geometry_table is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn draw_model(
                &mut self,
                list: &mut bt_render::gfx::display_list::DisplayList,
                position: Option<&bt_core::math::vec3::Vec3>,
                rotation: Option<&bt_core::math::vec3::Vec3>,
                scale: f32,
                offset: Option<[f32; 2]>,
                model: Option<crate::actors::framework::world::AssetRef>,
            ) -> bool {
                unreachable!(concat!(
                    "ModelRenderWorld::draw_model is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn light_actor(
                &mut self,
                actor: crate::actors::framework::array::ActorIndex,
                model: Option<crate::actors::framework::world::AssetRef>,
            ) {
                unreachable!(concat!(
                    "ModelRenderWorld::light_actor is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn new_bone_matrices(
                &mut self,
            ) -> Option<crate::actors::framework::components::BoneMatricesId> {
                unreachable!(concat!(
                    "ModelRenderWorld::new_bone_matrices is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn free_bone_matrices(
                &mut self,
                matrices: crate::actors::framework::components::BoneMatricesId,
            ) {
                unreachable!(concat!(
                    "ModelRenderWorld::free_bone_matrices is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn resize_bone_matrices(
                &mut self,
                matrices: crate::actors::framework::components::BoneMatricesId,
                skeleton: crate::actors::framework::world::ModelSectionRef,
            ) {
                unreachable!(concat!(
                    "ModelRenderWorld::resize_bone_matrices is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn bone_matrix_count(
                &mut self,
                matrices: Option<crate::actors::framework::components::BoneMatricesId>,
            ) -> i32 {
                unreachable!(concat!(
                    "ModelRenderWorld::bone_matrix_count is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn update_settings_matrices(
                &mut self,
                skeleton: Option<crate::actors::framework::world::ModelSectionRef>,
                pose: Self::Buffer,
            ) {
                unreachable!(concat!(
                    "ModelRenderWorld::update_settings_matrices is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn copy_bone_matrices_to_pool(
                &mut self,
                matrices: crate::actors::framework::components::BoneMatricesId,
            ) {
                unreachable!(concat!(
                    "ModelRenderWorld::copy_bone_matrices_to_pool is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn bone_position(
                &mut self,
                matrices: Option<crate::actors::framework::components::BoneMatricesId>,
                skeleton: Option<crate::actors::framework::world::ModelSectionRef>,
                bone: i32,
            ) -> Option<bt_core::math::vec3::Vec3> {
                unreachable!(concat!(
                    "ModelRenderWorld::bone_position is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn bone_matrix(
                &mut self,
                matrices: Option<crate::actors::framework::components::BoneMatricesId>,
                bone: i32,
            ) -> bt_core::math::matrix::Mat4 {
                unreachable!(concat!(
                    "ModelRenderWorld::bone_matrix is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn bone_matrix_list(
                &self,
                matrices: crate::actors::framework::components::BoneMatricesId,
            ) -> bt_render::model::bone_matrices::BoneMatrixList {
                unreachable!(concat!(
                    "ModelRenderWorld::bone_matrix_list is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn bone_overrides(
                &mut self,
                matrices: Option<crate::actors::framework::components::BoneMatricesId>,
            ) -> Option<crate::actors::framework::world::BoneOverridesRef> {
                unreachable!(concat!(
                    "ModelRenderWorld::bone_overrides is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn new_bone_overrides(
                &mut self,
                matrices: crate::actors::framework::components::BoneMatricesId,
                capacity: i32,
            ) -> crate::actors::framework::world::BoneOverridesRef {
                unreachable!(concat!(
                    "ModelRenderWorld::new_bone_overrides is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn reset_bone_overrides(
                &mut self,
                overrides: crate::actors::framework::world::BoneOverridesRef,
            ) {
                unreachable!(concat!(
                    "ModelRenderWorld::reset_bone_overrides is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn set_bone_override_weight(
                &mut self,
                overrides: crate::actors::framework::world::BoneOverridesRef,
                weight: f32,
            ) {
                unreachable!(concat!(
                    "ModelRenderWorld::set_bone_override_weight is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn add_bone_override(
                &mut self,
                overrides: Option<crate::actors::framework::world::BoneOverridesRef>,
                kind: bt_render::model::bone_overrides::OverrideKind,
                bone: u8,
                weight: f32,
                value: bt_core::math::vec3::Vec3,
            ) {
                unreachable!(concat!(
                    "ModelRenderWorld::add_bone_override is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn create_vertex_instance(
                &mut self,
                model: Option<crate::actors::framework::world::AssetRef>,
                model_id: u16,
                copies: i32,
                with_variant: bool,
                animation_id: u16,
                tint: Option<&bt_core::math::color::IntRgb>,
            ) -> Option<bt_render::model::vertex_instances::InstanceId> {
                unreachable!(concat!(
                    "ModelRenderWorld::create_vertex_instance is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn release_vertex_instance(
                &mut self,
                instance: bt_render::model::vertex_instances::InstanceId,
            ) {
                unreachable!(concat!(
                    "ModelRenderWorld::release_vertex_instance is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn instance_buffer(
                &mut self,
                instance: Option<bt_render::model::vertex_instances::InstanceId>,
                buffer: u32,
            ) -> Option<crate::actors::framework::world::VertexBufferRef> {
                unreachable!(concat!(
                    "ModelRenderWorld::instance_buffer is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn regenerate_variant(
                &mut self,
                instance: bt_render::model::vertex_instances::InstanceId,
                colours: &[u32; 512],
            ) {
                unreachable!(concat!(
                    "ModelRenderWorld::regenerate_variant is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn pose_vertices(
                &mut self,
                skinning: Option<crate::actors::framework::world::ModelSectionRef>,
                vertices: Option<crate::actors::framework::world::VertexBufferRef>,
            ) {
                unreachable!(concat!(
                    "ModelRenderWorld::pose_vertices is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn apply_morph_weights(
                &mut self,
                morphs: Option<crate::actors::framework::world::ModelSectionRef>,
                vertices: crate::actors::framework::world::VertexBufferRef,
                source: crate::actors::framework::world::VertexBufferRef,
                enabled: u8,
                weights: &[f32],
            ) {
                unreachable!(concat!(
                    "ModelRenderWorld::apply_morph_weights is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn transform_morphed_vertices(
                &mut self,
                morphs: Option<crate::actors::framework::world::ModelSectionRef>,
                vertices: crate::actors::framework::world::VertexBufferRef,
                source: crate::actors::framework::world::VertexBufferRef,
                enabled: u8,
                matrices: Option<crate::actors::framework::components::BoneMatricesId>,
            ) {
                unreachable!(concat!(
                    "ModelRenderWorld::transform_morphed_vertices is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn recolour_vertices(
                &mut self,
                vertices: Option<crate::actors::framework::world::VertexBufferRef>,
                source: crate::actors::framework::world::VertexBufferRef,
                colours: crate::actors::framework::world::RecolourSource<'_>,
            ) {
                unreachable!(concat!(
                    "ModelRenderWorld::recolour_vertices is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn set_mesh_group_vertices(
                &mut self,
                groups: crate::actors::framework::world::MeshGroupsRef,
                vertices: Option<crate::actors::framework::world::VertexBufferRef>,
            ) {
                unreachable!(concat!(
                    "ModelRenderWorld::set_mesh_group_vertices is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn set_mesh_group_other_vertices(
                &mut self,
                groups: crate::actors::framework::world::MeshGroupsRef,
                vertices: Option<crate::actors::framework::world::VertexBufferRef>,
            ) {
                unreachable!(concat!(
                    "ModelRenderWorld::set_mesh_group_other_vertices is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn new_mesh_groups(
                &mut self,
                model_asset: u16,
            ) -> Option<crate::actors::framework::world::MeshGroupsRef> {
                unreachable!(concat!(
                    "ModelRenderWorld::new_mesh_groups is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn free_mesh_groups(&mut self, groups: crate::actors::framework::world::MeshGroupsRef) {
                unreachable!(concat!(
                    "ModelRenderWorld::free_mesh_groups is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn mesh_group_ids(
                &mut self,
                groups: crate::actors::framework::world::MeshGroupsRef,
            ) -> Vec<i16> {
                unreachable!(concat!(
                    "ModelRenderWorld::mesh_group_ids is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn mesh_group_bounds(
                &mut self,
                groups: crate::actors::framework::world::MeshGroupsRef,
                mesh: i16,
            ) -> crate::world::mesh_fx::MeshBounds {
                unreachable!(concat!(
                    "ModelRenderWorld::mesh_group_bounds is not called by ",
                    $who
                ))
            }

            #[allow(unused_variables)]
            fn reset_animated_textures(&mut self) {
                unreachable!(concat!(
                    "ModelRenderWorld::reset_animated_textures is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn advance_animated_textures(&mut self) {
                unreachable!(concat!(
                    "ModelRenderWorld::advance_animated_textures is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn release_pending_vertex_instances(&mut self) {
                unreachable!(concat!(
                    "ModelRenderWorld::release_pending_vertex_instances is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn run_mesh_kernel(
                &mut self,
                groups: crate::actors::framework::world::MeshGroupsRef,
                mesh: i16,
                kernel: crate::world::mesh_fx::MeshKernel,
            ) {
                unreachable!(concat!(
                    "ModelRenderWorld::run_mesh_kernel is not called by ",
                    $who
                ))
            }
        }
    };
}

macro_rules! unreached_physics_world {
    ($world:ty, $who:literal) => {
        impl crate::actors::framework::world::PhysicsWorld for $world {
            k0d_update_bounce_unreached!("the K0-D additions");
            k0d_physics_world_stubs!("the K0-D additions");
            #[allow(unused_variables)]
            fn acquire_surface_attachment(
                &mut self,
            ) -> Option<crate::actors::framework::components::SurfaceAttachmentId> {
                unreachable!(concat!(
                    "PhysicsWorld::acquire_surface_attachment is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn release_surface_attachment(
                &mut self,
                attachment: crate::actors::framework::components::SurfaceAttachmentId,
            ) {
                unreachable!(concat!(
                    "PhysicsWorld::release_surface_attachment is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn set_bounce_angle(&mut self, angle: f32) {
                unreachable!(concat!(
                    "PhysicsWorld::set_bounce_angle is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn bounce_is_fresh(&mut self) -> bool {
                unreachable!(concat!(
                    "PhysicsWorld::bounce_is_fresh is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn spawn_with_bounce(
                &mut self,
                actor_id: crate::actors::framework::kind::ActorId,
                position: &bt_core::math::vec3::Vec3,
            ) {
                unreachable!(concat!(
                    "PhysicsWorld::spawn_with_bounce is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn slide_out_of_circle(
                &mut self,
                position: &mut bt_core::math::vec3::Vec3,
                previous: &bt_core::math::vec3::Vec3,
                centre: &bt_core::math::vec3::Vec3,
                radius: f32,
            ) -> bool {
                unreachable!(concat!(
                    "PhysicsWorld::slide_out_of_circle is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn init_carry(&mut self) {
                unreachable!(concat!("PhysicsWorld::init_carry is not called by ", $who))
            }
            #[allow(unused_variables)]
            fn free_carry(&mut self) {
                unreachable!(concat!("PhysicsWorld::free_carry is not called by ", $who))
            }
            #[allow(unused_variables)]
            fn clear_carry_slots(&mut self) {
                unreachable!(concat!(
                    "PhysicsWorld::clear_carry_slots is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn record_carried_players(&mut self) {
                unreachable!(concat!(
                    "PhysicsWorld::record_carried_players is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn move_carried_players(&mut self) {
                unreachable!(concat!(
                    "PhysicsWorld::move_carried_players is not called by ",
                    $who
                ))
            }
        }
    };
}

macro_rules! unreached_resource_world {
    ($world:ty, $who:literal) => {
        unreached_animation_traits!($world, $who);
        unreached_model_render_world!($world, $who);
        unreached_physics_world!($world, $who);
    };
}

macro_rules! unreached_model_core {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn cached_asset(&mut self, id: u16) -> Option<crate::actors::framework::world::AssetRef> {
            unreachable!(concat!("ModelWorld::cached_asset is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn asset_in_cache(&mut self, id: u16) -> bool {
            unreachable!(concat!(
                "ModelWorld::asset_in_cache is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn end_asset_use(&mut self, id: u16) {
            unreachable!(concat!("ModelWorld::end_asset_use is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn free_asset(&mut self, id: u16) {
            unreachable!(concat!("ModelWorld::free_asset is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn model_bounds(
            &mut self,
            model: crate::actors::framework::world::AssetRef,
        ) -> (bt_core::math::vec3::Vec3, f32) {
            unreachable!(concat!("ModelWorld::model_bounds is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn billboard_extent(
            &mut self,
            sprite: Option<crate::actors::framework::world::AssetRef>,
        ) -> i32 {
            unreachable!(concat!(
                "ModelWorld::billboard_extent is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn release_deferred_assets(&mut self) {
            unreachable!(concat!(
                "ModelWorld::release_deferred_assets is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn collect_unused_assets(&mut self, pass: i32) {
            unreachable!(concat!(
                "ModelWorld::collect_unused_assets is not called by ",
                $who
            ))
        }
    };
}

// ---- Wave 4b K0-D: the methods the 4b plans add to the service traits.

#[allow(unused_macros)]
macro_rules! k0d_manager_world_stubs {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn set_draw_enabled(&mut self, enabled: i32) {
            unreachable!(concat!(
                "ManagerWorld::set_draw_enabled is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn record_has(
            &mut self,
            record: Option<crate::world::manager::MapRecordRef>,
            options: crate::world::manager::MapOptions,
        ) -> bool {
            unreachable!(concat!("ManagerWorld::record_has is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn map_entrance(&mut self) -> i16 {
            unreachable!(concat!(
                "ManagerWorld::map_entrance is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn previous_map(&mut self) -> crate::world::manager::MapId {
            unreachable!(concat!(
                "ManagerWorld::previous_map is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_update_enabled(&mut self, enabled: i32) {
            unreachable!(concat!(
                "ManagerWorld::set_update_enabled is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn update_enabled(&mut self) -> i16 {
            unreachable!(concat!(
                "ManagerWorld::update_enabled is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn draw_enabled(&mut self) -> i16 {
            unreachable!(concat!(
                "ManagerWorld::draw_enabled is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn draw_switch(&self) -> i16 {
            unreachable!(concat!("ManagerWorld::draw_switch is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn set_world_state(&mut self, state: crate::world::manager::WorldState) {
            unreachable!(concat!(
                "ManagerWorld::set_world_state is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn update_world(&mut self) -> bool {
            unreachable!(concat!(
                "ManagerWorld::update_world is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn load_map(
            &mut self,
            map: crate::world::manager::MapId,
            entrance: i32,
            reload_level: bool,
            reset_game: bool,
        ) {
            unreachable!(concat!("ManagerWorld::load_map is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn unload_map(&mut self, flush: bool) {
            unreachable!(concat!("ManagerWorld::unload_map is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn change_map(&mut self, mode: i16) {
            unreachable!(concat!("ManagerWorld::change_map is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn load_environment_markers(&mut self) {
            unreachable!(concat!(
                "ManagerWorld::load_environment_markers is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn leave_environment_markers(&mut self) {
            unreachable!(concat!(
                "ManagerWorld::leave_environment_markers is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn environment_state_changed(&mut self, next: crate::world::manager::WorldState) {
            unreachable!(concat!(
                "ManagerWorld::environment_state_changed is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn game(&self) -> &crate::world::manager::GameCore {
            unreachable!(concat!("ManagerWorld::game is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn game_mut(&mut self) -> &mut crate::world::manager::GameCore {
            unreachable!(concat!("ManagerWorld::game_mut is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn free_map_subsystems(&mut self) {
            unreachable!(concat!(
                "ManagerWorld::free_map_subsystems is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn init_map_subsystems(
            &mut self,
            map: crate::world::manager::MapId,
            entrance: i32,
            setup_mode: i32,
        ) {
            unreachable!(concat!(
                "ManagerWorld::init_map_subsystems is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn apply_world_state(&mut self, state: crate::world::manager::WorldState) {
            unreachable!(concat!(
                "ManagerWorld::apply_world_state is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn store_map_state(&mut self, map: crate::world::manager::MapId) {
            unreachable!(concat!(
                "ManagerWorld::store_map_state is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn enter_level(&mut self, map: crate::world::manager::MapId, entrance: i32) {
            unreachable!(concat!("ManagerWorld::enter_level is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn leave_level(&mut self) {
            unreachable!(concat!("ManagerWorld::leave_level is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn prepare_map(&mut self, map: crate::world::manager::MapId) {
            unreachable!(concat!("ManagerWorld::prepare_map is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn set_level_from_map(
            &mut self,
            map: crate::world::manager::MapId,
        ) -> crate::world::manager::LevelId {
            unreachable!(concat!(
                "ManagerWorld::set_level_from_map is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn map_known(&mut self, map: crate::world::manager::MapId) -> bool {
            unreachable!(concat!("ManagerWorld::map_known is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn release_map(&mut self, save_settings: bool) {
            unreachable!(concat!("ManagerWorld::release_map is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn level_is_open(&mut self, level: crate::world::manager::LevelId) -> bool {
            unreachable!(concat!(
                "ManagerWorld::level_is_open is not called by ",
                $who
            ))
        }
    };
}

#[allow(unused_macros)]
macro_rules! k0d_scene_world_stubs {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn map_cube_size(&mut self) -> i32 {
            unreachable!(concat!("SceneWorld::map_cube_size is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn map_floor_level(&mut self) -> f32 {
            unreachable!(concat!(
                "SceneWorld::map_floor_level is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn play_bounds(&mut self) -> (bt_core::math::vec3::IntVec3, bt_core::math::vec3::IntVec3) {
            unreachable!(concat!("SceneWorld::play_bounds is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn section_value_at(&mut self, point: &bt_core::math::vec3::Vec3, value: &mut f32) -> i32 {
            unreachable!(concat!(
                "SceneWorld::section_value_at is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn init_map_model(&mut self) {
            unreachable!(concat!(
                "SceneWorld::init_map_model is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn load_map_model(&mut self, map: crate::world::manager::MapId) {
            unreachable!(concat!(
                "SceneWorld::load_map_model is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn finish_map_model_load(&mut self) {
            unreachable!(concat!(
                "SceneWorld::finish_map_model_load is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn free_map_model(&mut self) {
            unreachable!(concat!(
                "SceneWorld::free_map_model is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn update_map_sections(&mut self) {
            unreachable!(concat!(
                "SceneWorld::update_map_sections is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn refresh_map_sections(&mut self) {
            unreachable!(concat!(
                "SceneWorld::refresh_map_sections is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn update_map_lighting(&mut self) {
            unreachable!(concat!(
                "SceneWorld::update_map_lighting is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn map_layer_mesh_groups(
            &mut self,
            layer: crate::world::scene::MapLayer,
        ) -> Option<crate::actors::framework::world::MeshGroupsRef> {
            unreachable!(concat!(
                "SceneWorld::map_layer_mesh_groups is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn map_layer_model(
            &mut self,
            layer: crate::world::scene::MapLayer,
        ) -> Option<crate::actors::framework::world::AssetRef> {
            unreachable!(concat!(
                "SceneWorld::map_layer_model is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn map_points(&mut self) -> Option<bt_render::model::settings::ModelPointsHandle> {
            unreachable!(concat!("SceneWorld::map_points is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn grid_bounds(
            &mut self,
            low: &mut bt_core::math::vec3::IntVec3,
            high: &mut bt_core::math::vec3::IntVec3,
            divisor: i32,
        ) {
            unreachable!(concat!("SceneWorld::grid_bounds is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn set_layer_visible(&mut self, layer: crate::world::scene::MapLayer, visible: i32) {
            unreachable!(concat!(
                "SceneWorld::set_layer_visible is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_map_part(&mut self, part: i32, value: i32) {
            unreachable!(concat!("SceneWorld::set_map_part is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn apply_map_part_selectors(&mut self) {
            unreachable!(concat!(
                "SceneWorld::apply_map_part_selectors is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn map_has_sections(&mut self) -> u8 {
            unreachable!(concat!(
                "SceneWorld::map_has_sections is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn section_check(&mut self) -> crate::world::scene::map_layers::SectionCheck {
            unreachable!(concat!("SceneWorld::section_check is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn free_map_tint(&mut self) {
            unreachable!(concat!("SceneWorld::free_map_tint is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn reset_map_tint(&mut self) {
            unreachable!(concat!(
                "SceneWorld::reset_map_tint is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn update_map_tint(&mut self) {
            unreachable!(concat!(
                "SceneWorld::update_map_tint is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_map_tint_now(&mut self, red: i32, green: i32, blue: i32) {
            unreachable!(concat!(
                "SceneWorld::set_map_tint_now is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn free_sky(&mut self) {
            unreachable!(concat!("SceneWorld::free_sky is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn load_sky(&mut self) {
            unreachable!(concat!("SceneWorld::load_sky is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn load_sky_textures(&mut self, map: crate::world::manager::MapId) {
            unreachable!(concat!(
                "SceneWorld::load_sky_textures is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn advance_sky(&mut self) {
            unreachable!(concat!("SceneWorld::advance_sky is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn set_sky_part(&mut self, part: i32, value: i32) {
            unreachable!(concat!("SceneWorld::set_sky_part is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn sky_point(&mut self, layer: usize, index: i32) -> Option<bt_core::math::vec3::Vec3> {
            unreachable!(concat!("SceneWorld::sky_point is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn draw_world(&mut self, list: &mut bt_render::gfx::display_list::DisplayList, pane: i32) {
            unreachable!(concat!("SceneWorld::draw_world is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn draw_layer(
            &mut self,
            layer: crate::world::scene::DrawLayer,
            list: &mut bt_render::gfx::display_list::DisplayList,
        ) {
            unreachable!(concat!("SceneWorld::draw_layer is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn current_draw_layer(&mut self) -> i32 {
            unreachable!(concat!(
                "SceneWorld::current_draw_layer is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn collect_visible_cubes(&mut self) {
            unreachable!(concat!(
                "SceneWorld::collect_visible_cubes is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn draw_model_prop(
            &mut self,
            list: &mut bt_render::gfx::display_list::DisplayList,
            position: &bt_core::math::vec3::Vec3,
            rotation: &bt_core::math::vec3::Vec3,
            scale: f32,
            model: u16,
        ) {
            unreachable!(concat!(
                "SceneWorld::draw_model_prop is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn draw_sprite_prop(
            &mut self,
            list: &mut bt_render::gfx::display_list::DisplayList,
            sprite: &crate::world::scene::prop_draw::SpritePropDraw,
        ) {
            unreachable!(concat!(
                "SceneWorld::draw_sprite_prop is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn map_layer_geometry(
            &self,
            layer: crate::world::scene::MapLayer,
        ) -> crate::world::scene::LayerGeometry {
            unreachable!(concat!(
                "SceneWorld::map_layer_geometry is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn map_sections_enabled(&self) -> u8 {
            unreachable!(concat!(
                "SceneWorld::map_sections_enabled is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn map_opaque_bounds(
            &self,
        ) -> (bt_core::math::vec3::IntVec3, bt_core::math::vec3::IntVec3) {
            unreachable!(concat!(
                "SceneWorld::map_opaque_bounds is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn last_hit_model(&self) -> Option<crate::actors::framework::world::AssetRef> {
            unreachable!(concat!(
                "SceneWorld::last_hit_model is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_last_hit_model(&mut self, model: Option<crate::actors::framework::world::AssetRef>) {
            unreachable!(concat!(
                "SceneWorld::set_last_hit_model is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn load_map_textures(&mut self, map: crate::world::manager::MapId) {
            unreachable!(concat!(
                "SceneWorld::load_map_textures is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_up_map_layers(&mut self) {
            unreachable!(concat!(
                "SceneWorld::set_up_map_layers is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn free_map_model_data(&mut self) {
            unreachable!(concat!(
                "SceneWorld::free_map_model_data is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn prepare_sections_for_draw(&mut self) {
            unreachable!(concat!(
                "SceneWorld::prepare_sections_for_draw is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn draw_opaque_sections(&mut self, list: &mut bt_render::gfx::display_list::DisplayList) {
            unreachable!(concat!(
                "SceneWorld::draw_opaque_sections is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn draw_translucent_sections(
            &mut self,
            list: &mut bt_render::gfx::display_list::DisplayList,
        ) {
            unreachable!(concat!(
                "SceneWorld::draw_translucent_sections is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn refresh_sections(&mut self) {
            unreachable!(concat!(
                "SceneWorld::refresh_sections is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn update_sections(&mut self) {
            unreachable!(concat!(
                "SceneWorld::update_sections is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn sections_lost_player(&mut self) -> bool {
            unreachable!(concat!(
                "SceneWorld::sections_lost_player is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn free_sky_layers(&mut self) {
            unreachable!(concat!(
                "SceneWorld::free_sky_layers is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn load_sky_layers(&mut self) {
            unreachable!(concat!(
                "SceneWorld::load_sky_layers is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn load_sky_layer_textures(&mut self, map: crate::world::manager::MapId) {
            unreachable!(concat!(
                "SceneWorld::load_sky_layer_textures is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn advance_sprite_prop(&mut self, prop: crate::actors::framework::props::CubePropRef) {
            unreachable!(concat!(
                "SceneWorld::advance_sprite_prop is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn draw_plain_prop(
            &mut self,
            prop: crate::actors::framework::props::CubePropRef,
            list: &mut bt_render::gfx::display_list::DisplayList,
        ) {
            unreachable!(concat!(
                "SceneWorld::draw_plain_prop is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn update_vertex_effects(
            &mut self,
            effects: &mut crate::world::scene::map_layers::VertexEffects,
            section: Option<crate::actors::framework::world::ModelSectionRef>,
        ) {
            unreachable!(concat!(
                "SceneWorld::update_vertex_effects is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn apply_vertex_effects(
            &mut self,
            effects: &mut crate::world::scene::map_layers::VertexEffects,
            section: Option<crate::actors::framework::world::ModelSectionRef>,
            vertices: Option<crate::actors::framework::world::VertexBufferRef>,
        ) {
            unreachable!(concat!(
                "SceneWorld::apply_vertex_effects is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_vertex_effect_enabled(
            &mut self,
            effects: &mut crate::world::scene::map_layers::VertexEffects,
            section: Option<crate::actors::framework::world::ModelSectionRef>,
            id: i32,
            enabled: i32,
        ) -> bool {
            unreachable!(concat!(
                "SceneWorld::set_vertex_effect_enabled is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_mesh_effects_enabled(
            &mut self,
            owner: crate::actors::framework::world::MeshGroupsRef,
            enabled: i32,
        ) {
            unreachable!(concat!(
                "SceneWorld::set_mesh_effects_enabled is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_mesh_effects_enabled_except(
            &mut self,
            owner: crate::actors::framework::world::MeshGroupsRef,
            enabled: i32,
            kinds: u32,
        ) {
            unreachable!(concat!(
                "SceneWorld::set_mesh_effects_enabled_except is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_mesh_effect_enabled(
            &mut self,
            owner: crate::actors::framework::world::MeshGroupsRef,
            mesh: i32,
            enabled: i32,
        ) {
            unreachable!(concat!(
                "SceneWorld::set_mesh_effect_enabled is not called by ",
                $who
            ))
        }
    };
}

#[allow(unused_macros)]
macro_rules! k0d_grid_world_stubs {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn prop_with_id_and_value_nearby(
            &mut self,
            id: i32,
            value: u32,
            position: &bt_core::math::vec3::Vec3,
        ) -> Option<crate::actors::framework::props::NodePropRef> {
            unreachable!(concat!(
                "GridWorld::prop_with_id_and_value_nearby is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn count_props_with_id_below(&mut self, id: i32, limit: u32) -> i32 {
            unreachable!(concat!(
                "GridWorld::count_props_with_id_below is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn nearest_prop_position_by_id(
            &mut self,
            id: i32,
            reference: &bt_core::math::vec3::Vec3,
        ) -> Option<bt_core::math::vec3::Vec3> {
            unreachable!(concat!(
                "GridWorld::nearest_prop_position_by_id is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn nearest_prop_position_by_id_flat(
            &mut self,
            id: i32,
            reference: &bt_core::math::vec3::Vec3,
        ) -> Option<bt_core::math::vec3::Vec3> {
            unreachable!(concat!(
                "GridWorld::nearest_prop_position_by_id_flat is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn prop_with_value(
            &mut self,
            value: u32,
        ) -> Option<(
            crate::actors::framework::props::NodePropRef,
            crate::world::spatial::CubeRef,
        )> {
            unreachable!(concat!(
                "GridWorld::prop_with_value is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn send_message_around(
            &mut self,
            position: &bt_core::math::vec3::Vec3,
            message: crate::actors::framework::messages::Message,
            argument: i32,
        ) -> i32 {
            unreachable!(concat!(
                "GridWorld::send_message_around is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn cube_size(&mut self) -> i32 {
            unreachable!(concat!("GridWorld::cube_size is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn cube_at_coordinates(
            &mut self,
            coordinates: &bt_core::math::vec3::IntVec3,
        ) -> crate::world::spatial::CubeRef {
            unreachable!(concat!(
                "GridWorld::cube_at_coordinates is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn cube_range(
            &mut self,
            from: &bt_core::math::vec3::Vec3,
            to: &bt_core::math::vec3::Vec3,
            margin: f32,
        ) -> (bt_core::math::vec3::IntVec3, bt_core::math::vec3::IntVec3) {
            unreachable!(concat!("GridWorld::cube_range is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn prop_position_by_id_float(&mut self, id: i32) -> Option<bt_core::math::vec3::Vec3> {
            unreachable!(concat!(
                "GridWorld::prop_position_by_id_float is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn init_cube_grid(&mut self) {
            unreachable!(concat!("GridWorld::init_cube_grid is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn free_cube_grid(&mut self) {
            unreachable!(concat!("GridWorld::free_cube_grid is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn fill_draw_lists(&mut self, list: &mut bt_render::gfx::display_list::DisplayList) {
            unreachable!(concat!(
                "GridWorld::fill_draw_lists is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn read_cubes(&mut self, setup: &mut bt_assets::level::stream::Reader) {
            unreachable!(concat!("GridWorld::read_cubes is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn read_cube_extras(&mut self, setup: &mut bt_assets::level::stream::Reader) {
            unreachable!(concat!(
                "GridWorld::read_cube_extras is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn clamped_cube_coordinates(
            &mut self,
            coordinates: &mut bt_core::math::vec3::IntVec3,
            position: &bt_core::math::vec3::Vec3,
        ) {
            unreachable!(concat!(
                "GridWorld::clamped_cube_coordinates is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn find_cubes_with_nodes_around(
            &mut self,
            position: &bt_core::math::vec3::IntVec3,
        ) -> usize {
            unreachable!(concat!(
                "GridWorld::find_cubes_with_nodes_around is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn grid_layout(&self) -> crate::world::spatial::grid::GridLayout {
            unreachable!(concat!("GridWorld::grid_layout is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn nearby_node_cube(&self, index: usize) -> Option<crate::world::spatial::CubeRef> {
            unreachable!(concat!(
                "GridWorld::nearby_node_cube is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn count_layer_nodes(&mut self) {
            unreachable!(concat!(
                "GridWorld::count_layer_nodes is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn free_layer_counts(&mut self) {
            unreachable!(concat!(
                "GridWorld::free_layer_counts is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn layer_has_nodes(&mut self, layer: i32) -> bool {
            unreachable!(concat!(
                "GridWorld::layer_has_nodes is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_prop_filter(
            &mut self,
            filter: Option<crate::world::spatial::nearest_prop::PropFilter<Self>>,
            argument: i32,
        ) {
            unreachable!(concat!(
                "GridWorld::set_prop_filter is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn clear_prop_filter(&mut self) {
            unreachable!(concat!(
                "GridWorld::clear_prop_filter is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn begin_nearest_prop_search(
            &mut self,
            origin: &bt_core::math::vec3::IntVec3,
            kind: crate::world::spatial::nearest_prop::SearchKind,
            radius: u32,
        ) {
            unreachable!(concat!(
                "GridWorld::begin_nearest_prop_search is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn consider_cube_for_search(&mut self, cube: crate::world::spatial::CubeRef) {
            unreachable!(concat!(
                "GridWorld::consider_cube_for_search is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn nearest_prop_found(&mut self) -> Option<crate::world::spatial::nearest_prop::FoundProp> {
            unreachable!(concat!(
                "GridWorld::nearest_prop_found is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn build_cube_grid(&mut self) {
            unreachable!(concat!(
                "GridWorld::build_cube_grid is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn free_cube_grid_storage(&mut self) {
            unreachable!(concat!(
                "GridWorld::free_cube_grid_storage is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn read_cube_section(&mut self, setup: &mut bt_assets::level::stream::Reader) {
            unreachable!(concat!(
                "GridWorld::read_cube_section is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn read_cube_extra_section(&mut self, setup: &mut bt_assets::level::stream::Reader) {
            unreachable!(concat!(
                "GridWorld::read_cube_extra_section is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn spawn_actors_in_cubes(&mut self) {
            unreachable!(concat!(
                "GridWorld::spawn_actors_in_cubes is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn finish_cubes(&mut self) {
            unreachable!(concat!("GridWorld::finish_cubes is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn collect_zones_in_cubes(&mut self) {
            unreachable!(concat!(
                "GridWorld::collect_zones_in_cubes is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn first_prop_with_id_near(
            &mut self,
            id: i32,
            position: &bt_core::math::vec3::Vec3,
        ) -> Option<crate::actors::framework::props::node::NodePropRef> {
            unreachable!(concat!(
                "GridWorld::first_prop_with_id_near is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn first_prop_with_id_near_actor(
            &mut self,
            id: i32,
            actor: Option<crate::actors::framework::array::ActorIndex>,
        ) -> Option<crate::actors::framework::props::node::NodePropRef> {
            unreachable!(concat!(
                "GridWorld::first_prop_with_id_near_actor is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn prop_position_by_id(&mut self, id: i32) -> Option<bt_core::math::vec3::IntVec3> {
            unreachable!(concat!(
                "GridWorld::prop_position_by_id is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn nearest_prop_with_ids(
            &mut self,
            ids: &[i32],
            position: &bt_core::math::vec3::Vec3,
        ) -> Option<crate::actors::framework::props::node::NodePropRef> {
            unreachable!(concat!(
                "GridWorld::nearest_prop_with_ids is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn nearest_prop_with_ids_nearby(
            &mut self,
            ids: &[i32],
            position: &bt_core::math::vec3::Vec3,
        ) -> Option<crate::actors::framework::props::node::NodePropRef> {
            unreachable!(concat!(
                "GridWorld::nearest_prop_with_ids_nearby is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn all_node_props(
            &mut self,
        ) -> Vec<(crate::actors::framework::props::node::NodePropRef, i32)> {
            unreachable!(concat!("GridWorld::all_node_props is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn highest_prop_value(&mut self) -> u32 {
            unreachable!(concat!(
                "GridWorld::highest_prop_value is not called by ",
                $who
            ))
        }
    };
}

#[allow(unused_macros)]
macro_rules! k0d_geometry_world_stubs {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn map_sweep_hit(
            &mut self,
            from: &bt_core::math::vec3::Vec3,
            to: &mut bt_core::math::vec3::Vec3,
            radius: f32,
            normal: &mut bt_core::math::vec3::Vec3,
            steps: i32,
            skip: crate::world::spatial::SurfaceFlags,
        ) -> Option<crate::world::spatial::TriangleHit> {
            unreachable!(concat!(
                "GeometryWorld::map_sweep_hit is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn map_ray_hit(
            &mut self,
            from: &bt_core::math::vec3::Vec3,
            towards: &mut bt_core::math::vec3::Vec3,
            normal: &mut bt_core::math::vec3::Vec3,
            skip: crate::world::spatial::SurfaceFlags,
            length: f32,
        ) -> Option<crate::world::spatial::TriangleHit> {
            unreachable!(concat!(
                "GeometryWorld::map_ray_hit is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn ground_height_below(&mut self, position: &bt_core::math::vec3::Vec3) -> f32 {
            unreachable!(concat!(
                "GeometryWorld::ground_height_below is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn model_segment_hit(
            &mut self,
            model: &crate::world::spatial::PlacedModel<'_>,
            from: &bt_core::math::vec3::Vec3,
            to: &mut bt_core::math::vec3::Vec3,
            normal: &mut bt_core::math::vec3::Vec3,
            skip: crate::world::spatial::SurfaceFlags,
        ) -> Option<crate::world::spatial::TriangleHit> {
            unreachable!(concat!(
                "GeometryWorld::model_segment_hit is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn model_sweep_hit(
            &mut self,
            model: &crate::world::spatial::PlacedModel<'_>,
            from: &bt_core::math::vec3::Vec3,
            to: &mut bt_core::math::vec3::Vec3,
            radius: f32,
            normal: &mut bt_core::math::vec3::Vec3,
            steps: i32,
            skip: crate::world::spatial::SurfaceFlags,
        ) -> Option<crate::world::spatial::TriangleHit> {
            unreachable!(concat!(
                "GeometryWorld::model_sweep_hit is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn model_sphere_hit(
            &mut self,
            model: &crate::world::spatial::PlacedModel<'_>,
            centre: &mut bt_core::math::vec3::Vec3,
            radius: f32,
            normal: &mut bt_core::math::vec3::Vec3,
            skip: crate::world::spatial::SurfaceFlags,
        ) -> Option<crate::world::spatial::TriangleHit> {
            unreachable!(concat!(
                "GeometryWorld::model_sphere_hit is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn section_water_level_at(&mut self, point: &bt_core::math::vec3::Vec3) -> Option<f32> {
            unreachable!(concat!(
                "GeometryWorld::section_water_level_at is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn map_sphere_hit(
            &mut self,
            centre: &mut bt_core::math::vec3::Vec3,
            radius: f32,
            normal: &mut bt_core::math::vec3::Vec3,
            skip: crate::world::spatial::SurfaceFlags,
        ) -> Option<crate::world::spatial::TriangleHit> {
            unreachable!(concat!(
                "GeometryWorld::map_sphere_hit is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn map_hit_model(&mut self) -> Option<crate::actors::framework::world::AssetRef> {
            unreachable!(concat!(
                "GeometryWorld::map_hit_model is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_map_hit_model(&mut self, model: Option<crate::actors::framework::world::AssetRef>) {
            unreachable!(concat!(
                "GeometryWorld::set_map_hit_model is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn gather_map_floor_triangles(
            &mut self,
            from: &bt_core::math::vec3::Vec3,
            to: &bt_core::math::vec3::Vec3,
            found: &mut Vec<crate::world::spatial::floor_query::FloorTriangle>,
            limit: i32,
            min_normal_y: f32,
        ) -> i32 {
            unreachable!(concat!(
                "GeometryWorld::gather_map_floor_triangles is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn map_path_is_clear(
            &mut self,
            from: &bt_core::math::vec3::Vec3,
            to: &bt_core::math::vec3::Vec3,
            direction: &bt_core::math::vec3::Vec3,
            normal_y_limit: f32,
        ) -> bool {
            unreachable!(concat!(
                "GeometryWorld::map_path_is_clear is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn register_map_collision(&mut self) {
            unreachable!(concat!(
                "GeometryWorld::register_map_collision is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn in_map_bounds(&mut self, position: &bt_core::math::vec3::Vec3) -> bool {
            unreachable!(concat!(
                "GeometryWorld::in_map_bounds is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn init_world_bounds(
            &mut self,
            check: &mut crate::world::spatial::world_bounds::WorldBoundsCheck,
        ) {
            unreachable!(concat!(
                "GeometryWorld::init_world_bounds is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn check_world_bounds(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            check: &mut crate::world::spatial::world_bounds::WorldBoundsCheck,
        ) {
            unreachable!(concat!(
                "GeometryWorld::check_world_bounds is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn sections_segment_hit(
            &mut self,
            from: &bt_core::math::vec3::Vec3,
            to: &mut bt_core::math::vec3::Vec3,
            normal: &mut bt_core::math::vec3::Vec3,
            skip: crate::world::spatial::SurfaceFlags,
        ) -> Option<crate::world::spatial::TriangleHit> {
            unreachable!(concat!(
                "GeometryWorld::sections_segment_hit is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn sections_sweep_hit(
            &mut self,
            from: &bt_core::math::vec3::Vec3,
            to: &mut bt_core::math::vec3::Vec3,
            radius: f32,
            normal: &mut bt_core::math::vec3::Vec3,
            steps: i32,
            skip: crate::world::spatial::SurfaceFlags,
        ) -> Option<crate::world::spatial::TriangleHit> {
            unreachable!(concat!(
                "GeometryWorld::sections_sweep_hit is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn sections_sphere_hit(
            &mut self,
            centre: &mut bt_core::math::vec3::Vec3,
            radius: f32,
            normal: &mut bt_core::math::vec3::Vec3,
            skip: crate::world::spatial::SurfaceFlags,
        ) -> Option<crate::world::spatial::TriangleHit> {
            unreachable!(concat!(
                "GeometryWorld::sections_sphere_hit is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn mark_water_map(&mut self) {
            unreachable!(concat!(
                "GeometryWorld::mark_water_map is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn gather_section_floor_triangles(
            &mut self,
            from: &bt_core::math::vec3::Vec3,
            to: &bt_core::math::vec3::Vec3,
            found: &mut Vec<crate::world::spatial::floor_query::FloorTriangle>,
            limit: i32,
            min_normal_y: f32,
        ) -> i32 {
            unreachable!(concat!(
                "GeometryWorld::gather_section_floor_triangles is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn sections_path_is_clear(
            &mut self,
            from: &bt_core::math::vec3::Vec3,
            to: &bt_core::math::vec3::Vec3,
            direction: &bt_core::math::vec3::Vec3,
            normal_y_limit: f32,
        ) -> bool {
            unreachable!(concat!(
                "GeometryWorld::sections_path_is_clear is not called by ",
                $who
            ))
        }
    };
}

#[allow(unused_macros)]
macro_rules! k0d_zone_world_stubs {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn in_region(
            &mut self,
            position: &bt_core::math::vec3::Vec3,
            cursor: &mut crate::world::spatial::ZoneCursor,
            height: i32,
            kinds: i32,
        ) -> bool {
            unreachable!(concat!("ZoneWorld::in_region is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn region_set(&mut self, group: i32) -> i32 {
            unreachable!(concat!("ZoneWorld::region_set is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn set_region_set_enabled(&mut self, set: i32, enabled: i32) {
            unreachable!(concat!(
                "ZoneWorld::set_region_set_enabled is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn reset_zone_bounds(&mut self) {
            unreachable!(concat!(
                "ZoneWorld::reset_zone_bounds is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn end_zone_bounds(&mut self) {
            unreachable!(concat!(
                "ZoneWorld::end_zone_bounds is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn sort_zone_volumes(&mut self) {
            unreachable!(concat!(
                "ZoneWorld::sort_zone_volumes is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn merge_zone_groups(&mut self) {
            unreachable!(concat!(
                "ZoneWorld::merge_zone_groups is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn finish_zone_bounds(&mut self) {
            unreachable!(concat!(
                "ZoneWorld::finish_zone_bounds is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_region_group_enabled(&mut self, group: i32, enabled: bool) {
            unreachable!(concat!(
                "ZoneWorld::set_region_group_enabled is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn sound_area_set(&mut self, group: i32) -> i32 {
            unreachable!(concat!("ZoneWorld::sound_area_set is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn sound_area_has_reverb(&mut self, group: i32) -> bool {
            unreachable!(concat!(
                "ZoneWorld::sound_area_has_reverb is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn in_sound_area(
            &mut self,
            position: &bt_core::math::vec3::Vec3,
            cursor: &mut crate::world::spatial::ZoneCursor,
        ) -> bool {
            unreachable!(concat!("ZoneWorld::in_sound_area is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn open_territory_group_at(&mut self, position: &bt_core::math::vec3::Vec3) -> i32 {
            unreachable!(concat!(
                "ZoneWorld::open_territory_group_at is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn random_point_in_territory_above(
            &mut self,
            group: i32,
            min_y: f32,
        ) -> bt_core::math::vec3::Vec3 {
            unreachable!(concat!(
                "ZoneWorld::random_point_in_territory_above is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn clear_zone_lists(&mut self) {
            unreachable!(concat!(
                "ZoneWorld::clear_zone_lists is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn allocate_zone_bounds(&mut self) {
            unreachable!(concat!(
                "ZoneWorld::allocate_zone_bounds is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn release_zone_bounds(&mut self) {
            unreachable!(concat!(
                "ZoneWorld::release_zone_bounds is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn sort_volumes_in_groups(&mut self) {
            unreachable!(concat!(
                "ZoneWorld::sort_volumes_in_groups is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn merge_overlapping_groups(&mut self) {
            unreachable!(concat!(
                "ZoneWorld::merge_overlapping_groups is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn close_zone_groups(&mut self) {
            unreachable!(concat!(
                "ZoneWorld::close_zone_groups is not called by ",
                $who
            ))
        }
    };
}

#[allow(unused_macros)]
macro_rules! k0d_trigger_world_stubs {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn init_trigger_kinds(&mut self) {
            unreachable!(concat!(
                "TriggerWorld::init_trigger_kinds is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn collect_trigger_kinds(&mut self) {
            unreachable!(concat!(
                "TriggerWorld::collect_trigger_kinds is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn camera_path_of_selector(&mut self, selector: i32) -> i32 {
            unreachable!(concat!(
                "TriggerWorld::camera_path_of_selector is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn camera_path_node_id(&mut self, path: i32) -> i32 {
            unreachable!(concat!(
                "TriggerWorld::camera_path_node_id is not called by ",
                $who
            ))
        }
    };
}

#[allow(unused_macros)]
macro_rules! k0d_mesh_fx_world_stubs {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn update_mesh_bounce_before_actors(&mut self) {
            unreachable!(concat!(
                "MeshFxWorld::update_mesh_bounce_before_actors is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn update_mesh_bounce_after_actors(&mut self) {
            unreachable!(concat!(
                "MeshFxWorld::update_mesh_bounce_after_actors is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn find_mesh_controller(
            &mut self,
            actor: crate::actors::framework::array::ActorIndex,
            id: i32,
        ) -> Option<crate::world::mesh_fx::MeshEffectSlot> {
            unreachable!(concat!(
                "MeshFxWorld::find_mesh_controller is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn running_flash_effect(
            &mut self,
            id: i32,
        ) -> Option<crate::world::mesh_fx::MeshEffectSlot> {
            unreachable!(concat!(
                "MeshFxWorld::running_flash_effect is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn mesh_fx_groups(
            &mut self,
            actor: crate::actors::framework::array::ActorIndex,
        ) -> Option<crate::actors::framework::world::MeshGroupsRef> {
            unreachable!(concat!(
                "MeshFxWorld::mesh_fx_groups is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn mesh_fx_making_for(&mut self) -> Option<crate::actors::framework::markers::MarkerId> {
            unreachable!(concat!(
                "MeshFxWorld::mesh_fx_making_for is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn rebind_mesh_fx(
            &mut self,
            actor: crate::actors::framework::array::ActorIndex,
            groups: crate::actors::framework::world::MeshGroupsRef,
        ) {
            unreachable!(concat!(
                "MeshFxWorld::rebind_mesh_fx is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn init_controller(
            &mut self,
            effect: &mut crate::world::mesh_fx::ControllerEffect,
            range_index: i32,
            groups: crate::actors::framework::world::MeshGroupsRef,
            mesh: i16,
        ) {
            unreachable!(concat!(
                "MeshFxWorld::init_controller is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn update_controller(
            &mut self,
            effect: &mut crate::world::mesh_fx::ControllerEffect,
            groups: crate::actors::framework::world::MeshGroupsRef,
            mesh: i16,
        ) {
            unreachable!(concat!(
                "MeshFxWorld::update_controller is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn release_controller(&mut self, effect: &mut crate::world::mesh_fx::ControllerEffect) {
            unreachable!(concat!(
                "MeshFxWorld::release_controller is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn init_map_mesh_wave(
            &mut self,
            wave: &mut crate::world::mesh_fx::MapMeshWave,
            argument: i32,
            groups: crate::actors::framework::world::MeshGroupsRef,
            mesh: i16,
        ) {
            unreachable!(concat!(
                "MeshFxWorld::init_map_mesh_wave is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn init_mesh_effect(
            &mut self,
            kind: crate::world::mesh_fx::LeafKind,
            slot: crate::world::mesh_fx::MeshEffectSlot,
            range_index: i32,
            groups: crate::actors::framework::world::MeshGroupsRef,
            mesh: i16,
            host: crate::world::mesh_fx::MeshEffectHost,
        ) {
            unreachable!(concat!(
                "MeshFxWorld::init_mesh_effect is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn update_mesh_effect(
            &mut self,
            kind: crate::world::mesh_fx::LeafKind,
            slot: crate::world::mesh_fx::MeshEffectSlot,
            groups: crate::actors::framework::world::MeshGroupsRef,
            mesh: i16,
        ) {
            unreachable!(concat!(
                "MeshFxWorld::update_mesh_effect is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn release_mesh_effect(
            &mut self,
            kind: crate::world::mesh_fx::LeafKind,
            slot: crate::world::mesh_fx::MeshEffectSlot,
        ) {
            unreachable!(concat!(
                "MeshFxWorld::release_mesh_effect is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn mesh_bounce_before_actors(&mut self) {
            unreachable!(concat!(
                "MeshFxWorld::mesh_bounce_before_actors is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn mesh_bounce_after_actors(&mut self) {
            unreachable!(concat!(
                "MeshFxWorld::mesh_bounce_after_actors is not called by ",
                $who
            ))
        }

        #[allow(unused_variables)]
        fn has_map_mesh_effects(&self) -> bool {
            unreachable!(concat!(
                "MeshFxWorld::has_map_mesh_effects is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn update_map_mesh_effects(&mut self) {
            unreachable!(concat!(
                "MeshFxWorld::update_map_mesh_effects is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn init_map_mesh_effects(&mut self) {
            unreachable!(concat!(
                "MeshFxWorld::init_map_mesh_effects is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn free_map_mesh_effects(&mut self) {
            unreachable!(concat!(
                "MeshFxWorld::free_map_mesh_effects is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn create_mesh_effects(
            &mut self,
            owner: crate::actors::framework::world::MeshGroupsRef,
            host: crate::world::mesh_fx::MeshEffectHost,
        ) {
            unreachable!(concat!(
                "MeshFxWorld::create_mesh_effects is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn remove_mesh_effects(&mut self, owner: crate::actors::framework::world::MeshGroupsRef) {
            unreachable!(concat!(
                "MeshFxWorld::remove_mesh_effects is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_mesh_effects_enabled(
            &mut self,
            owner: crate::actors::framework::world::MeshGroupsRef,
            enabled: i32,
        ) {
            unreachable!(concat!(
                "MeshFxWorld::set_mesh_effects_enabled is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_mesh_effects_enabled_except(
            &mut self,
            owner: crate::actors::framework::world::MeshGroupsRef,
            enabled: i32,
            kinds: crate::world::mesh_fx::registry::MapMeshEffectKinds,
        ) {
            unreachable!(concat!(
                "MeshFxWorld::set_mesh_effects_enabled_except is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_mesh_effect_enabled(
            &mut self,
            owner: crate::actors::framework::world::MeshGroupsRef,
            mesh: i32,
            enabled: i32,
        ) {
            unreachable!(concat!(
                "MeshFxWorld::set_mesh_effect_enabled is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn new_vertex_effects(
            &mut self,
            section: Option<crate::actors::framework::world::ModelSectionRef>,
            vertices: Option<crate::actors::framework::world::VertexBufferRef>,
            tint: [i32; 3],
        ) -> Option<Box<crate::world::scene::map_layers::VertexEffects>> {
            unreachable!(concat!(
                "MeshFxWorld::new_vertex_effects is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn free_vertex_effects(
            &mut self,
            effects: Box<crate::world::scene::map_layers::VertexEffects>,
            section: Option<crate::actors::framework::world::ModelSectionRef>,
        ) {
            unreachable!(concat!(
                "MeshFxWorld::free_vertex_effects is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn update_vertex_effects(
            &mut self,
            effects: &mut crate::world::scene::map_layers::VertexEffects,
            section: Option<crate::actors::framework::world::ModelSectionRef>,
        ) {
            unreachable!(concat!(
                "MeshFxWorld::update_vertex_effects is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn apply_vertex_effects(
            &mut self,
            effects: &mut crate::world::scene::map_layers::VertexEffects,
            section: Option<crate::actors::framework::world::ModelSectionRef>,
            vertices: Option<crate::actors::framework::world::VertexBufferRef>,
        ) {
            unreachable!(concat!(
                "MeshFxWorld::apply_vertex_effects is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_vertex_effect_enabled(
            &mut self,
            effects: &mut crate::world::scene::map_layers::VertexEffects,
            section: Option<crate::actors::framework::world::ModelSectionRef>,
            id: i32,
            enabled: i32,
        ) -> bool {
            unreachable!(concat!(
                "MeshFxWorld::set_vertex_effect_enabled is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn create_mesh_effect_as(
            &mut self,
            owner: crate::actors::framework::world::MeshGroupsRef,
            range_id: i32,
            mesh: i32,
            host: crate::world::mesh_fx::MeshEffectHost,
        ) {
            unreachable!(concat!(
                "MeshFxWorld::create_mesh_effect_as is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn find_map_glow_alpha(
            &mut self,
            mesh: i32,
        ) -> Option<crate::world::mesh_fx::registry::MapEffectIndex> {
            unreachable!(concat!(
                "MeshFxWorld::find_map_glow_alpha is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn glow_alpha_level(
            &mut self,
            effect: crate::world::mesh_fx::registry::MapEffectIndex,
        ) -> f32 {
            unreachable!(concat!(
                "MeshFxWorld::glow_alpha_level is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn find_map_controller(
            &mut self,
            mesh: i32,
        ) -> Option<crate::world::mesh_fx::registry::MapEffectIndex> {
            unreachable!(concat!(
                "MeshFxWorld::find_map_controller is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn map_controller_mut(
            &mut self,
            effect: crate::world::mesh_fx::registry::MapEffectIndex,
        ) -> &mut crate::world::mesh_fx::ControllerEffect {
            unreachable!(concat!(
                "MeshFxWorld::map_controller_mut is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn find_map_wibble(
            &mut self,
            owner: crate::actors::framework::world::MeshGroupsRef,
            mesh: i32,
        ) -> Option<crate::world::mesh_fx::registry::MapEffectIndex> {
            unreachable!(concat!(
                "MeshFxWorld::find_map_wibble is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_wibble_height_offset(
            &mut self,
            effect: crate::world::mesh_fx::registry::MapEffectIndex,
            offset: i16,
        ) {
            unreachable!(concat!(
                "MeshFxWorld::set_wibble_height_offset is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn water_height(&mut self, effect: crate::world::mesh_fx::registry::MapEffectIndex) -> i16 {
            unreachable!(concat!("MeshFxWorld::water_height is not called by ", $who))
        }
    };
}

#[allow(unused_macros)]
macro_rules! k0d_collision_world_stubs {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn sphere_hit(
            &mut self,
            centre: &mut bt_core::math::vec3::Vec3,
            radius: f32,
            normal: &mut bt_core::math::vec3::Vec3,
            skip: crate::world::spatial::SurfaceFlags,
        ) -> Option<crate::world::spatial::TriangleHit> {
            unreachable!(concat!(
                "CollisionWorld::sphere_hit is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn segment_hit_with_margin(
            &mut self,
            from: &bt_core::math::vec3::Vec3,
            to: &mut bt_core::math::vec3::Vec3,
            normal: &mut bt_core::math::vec3::Vec3,
            skip: crate::world::spatial::SurfaceFlags,
            margin: f32,
        ) -> Option<crate::world::spatial::TriangleHit> {
            unreachable!(concat!(
                "CollisionWorld::segment_hit_with_margin is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn short_sweep_hit(
            &mut self,
            from: &bt_core::math::vec3::Vec3,
            to: &mut bt_core::math::vec3::Vec3,
            radius: f32,
            normal: &mut bt_core::math::vec3::Vec3,
            steps: i32,
            skip: crate::world::spatial::SurfaceFlags,
        ) -> Option<crate::world::spatial::TriangleHit> {
            unreachable!(concat!(
                "CollisionWorld::short_sweep_hit is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn register_provider(&mut self, provider: crate::subsystems::collision::CollisionProvider) {
            unreachable!(concat!(
                "CollisionWorld::register_provider is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn sweep_hit(
            &mut self,
            from: &bt_core::math::vec3::Vec3,
            to: &mut bt_core::math::vec3::Vec3,
            radius: f32,
            normal: &mut bt_core::math::vec3::Vec3,
            steps: i32,
            skip: crate::world::spatial::SurfaceFlags,
        ) -> Option<crate::world::spatial::TriangleHit> {
            unreachable!(concat!("CollisionWorld::sweep_hit is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn register_collision_providers(&mut self, cell_size: f32) {
            unreachable!(concat!(
                "CollisionWorld::register_collision_providers is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_query_margin(&mut self, margin: f32) {
            unreachable!(concat!(
                "CollisionWorld::set_query_margin is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_querier(&mut self, mode: i16, asker: crate::subsystems::collision::Asker) {
            unreachable!(concat!(
                "CollisionWorld::set_querier is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn clear_querier(&mut self) {
            unreachable!(concat!(
                "CollisionWorld::clear_querier is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn probe(
            &mut self,
            position: &bt_core::math::vec3::Vec3,
            from_y: f32,
            to_y: f32,
            skip: crate::world::spatial::SurfaceFlags,
        ) -> (
            Option<crate::world::spatial::TriangleHit>,
            crate::subsystems::collision::queries::GroundHit,
        ) {
            unreachable!(concat!("CollisionWorld::probe is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn probe_in_steps(
            &mut self,
            position: &bt_core::math::vec3::Vec3,
            from_y: f32,
            to_y: f32,
            skip: crate::world::spatial::SurfaceFlags,
        ) -> (
            Option<crate::world::spatial::TriangleHit>,
            crate::subsystems::collision::queries::GroundHit,
        ) {
            unreachable!(concat!(
                "CollisionWorld::probe_in_steps is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn copy_hit_triangle(
            &mut self,
            hit: crate::world::spatial::TriangleHit,
        ) -> crate::world::spatial::CollisionTriangle {
            unreachable!(concat!(
                "CollisionWorld::copy_hit_triangle is not called by ",
                $who
            ))
        }
    };
}

#[allow(unused_macros)]
macro_rules! k0d_physics_world_stubs {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn carry_contact(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            carrier: crate::actors::framework::markers::MarkerId,
            contact: &bt_core::math::vec3::Vec3,
            triangle: Option<crate::world::spatial::TriangleHit>,
        ) {
            unreachable!(concat!(
                "PhysicsWorld::carry_contact is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn last_wall_normal(&self) -> bt_core::math::vec3::Vec3 {
            unreachable!(concat!(
                "PhysicsWorld::last_wall_normal is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn last_step_end(&self) -> bt_core::math::vec3::Vec3 {
            unreachable!(concat!(
                "PhysicsWorld::last_step_end is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn move_actor(
            &mut self,
            actor: crate::actors::framework::array::ActorIndex,
            motion: &mut crate::subsystems::physics::steps::Motion,
            steps: crate::subsystems::physics::steps::MoveSteps,
        ) -> crate::subsystems::physics::steps::MoveResult {
            unreachable!(concat!("PhysicsWorld::move_actor is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn move_actor_or_stay(
            &mut self,
            actor: crate::actors::framework::array::ActorIndex,
            motion: &mut crate::subsystems::physics::steps::Motion,
            steps: crate::subsystems::physics::steps::MoveSteps,
            undo_on: crate::subsystems::physics::steps::MoveResult,
        ) -> crate::subsystems::physics::steps::MoveResult {
            unreachable!(concat!(
                "PhysicsWorld::move_actor_or_stay is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn move_actor_keep_if_all(
            &mut self,
            actor: crate::actors::framework::array::ActorIndex,
            motion: &mut crate::subsystems::physics::steps::Motion,
            steps: crate::subsystems::physics::steps::MoveSteps,
            keep_on: crate::subsystems::physics::steps::MoveResult,
        ) -> crate::subsystems::physics::steps::MoveResult {
            unreachable!(concat!(
                "PhysicsWorld::move_actor_keep_if_all is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn turn_and_move(
            &mut self,
            actor: crate::actors::framework::array::ActorIndex,
            motion: &mut crate::subsystems::physics::steps::Motion,
            target: &bt_core::math::vec3::Vec3,
            speed: f32,
            max_turn: i32,
            steps: crate::subsystems::physics::steps::MoveSteps,
        ) -> crate::subsystems::physics::steps::MoveResult {
            unreachable!(concat!(
                "PhysicsWorld::turn_and_move is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn move_actor_scaled(
            &mut self,
            actor: crate::actors::framework::array::ActorIndex,
            motion: &mut crate::subsystems::physics::steps::Motion,
            steps: crate::subsystems::physics::steps::MoveSteps,
            speed_scale: f32,
        ) -> crate::subsystems::physics::steps::MoveResult {
            unreachable!(concat!(
                "PhysicsWorld::move_actor_scaled is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn init_bounce(&mut self) {
            unreachable!(concat!("PhysicsWorld::init_bounce is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn free_bounce(&mut self) {
            unreachable!(concat!("PhysicsWorld::free_bounce is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn keep_out_of_cylinder(
            &mut self,
            centre: &bt_core::math::vec3::Vec3,
            y_max: f32,
            y_min: f32,
            radius: f32,
            mask: u32,
        ) -> u32 {
            unreachable!(concat!(
                "PhysicsWorld::keep_out_of_cylinder is not called by ",
                $who
            ))
        }
    };
}

#[allow(unused_macros)]
macro_rules! k0d_path_world_stubs {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn advance_path_clock(&mut self) {
            unreachable!(concat!(
                "PathWorld::advance_path_clock is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn path_position(
            &mut self,
            path: crate::subsystems::paths::PathId,
            t: f32,
        ) -> bt_core::math::vec3::Vec3 {
            unreachable!(concat!("PathWorld::path_position is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn path_tangent(
            &mut self,
            path: crate::subsystems::paths::PathId,
            t: f32,
        ) -> bt_core::math::vec3::Vec3 {
            unreachable!(concat!("PathWorld::path_tangent is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn path_arc_length(
            &mut self,
            path: crate::subsystems::paths::PathId,
            from: f32,
            to: f32,
            steps: i32,
        ) -> f32 {
            unreachable!(concat!(
                "PathWorld::path_arc_length is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn advance_path_parameter(
            &mut self,
            path: crate::subsystems::paths::PathId,
            t: f32,
            distance: f32,
        ) -> f32 {
            unreachable!(concat!(
                "PathWorld::advance_path_parameter is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn visible_path_parameter(
            &mut self,
            path: crate::subsystems::paths::PathId,
            t: f32,
            point: &bt_core::math::vec3::Vec3,
            skip: crate::world::spatial::SurfaceFlags,
        ) -> f32 {
            unreachable!(concat!(
                "PathWorld::visible_path_parameter is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn find_path_at_point(
            &mut self,
            position: &bt_core::math::vec3::Vec3,
        ) -> crate::subsystems::paths::PathId {
            unreachable!(concat!(
                "PathWorld::find_path_at_point is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn advance_timed_spline(
            &mut self,
            spline: &mut crate::subsystems::paths::timed_spline::TimedSpline,
            time: f32,
            new_time: f32,
        ) {
            unreachable!(concat!(
                "PathWorld::advance_timed_spline is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn new_timed_spline(
            &mut self,
            count: i32,
            vector_channels: i32,
            scalar_channels: i32,
        ) -> crate::subsystems::paths::timed_spline::TimedSpline {
            unreachable!(concat!(
                "PathWorld::new_timed_spline is not called by ",
                $who
            ))
        }
    };
}

#[allow(unused_macros)]
macro_rules! k0d_camera_world_stubs {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn init_views(&mut self, map: crate::world::manager::MapId, entrance: i32) {
            unreachable!(concat!("CameraWorld::init_views is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn free_views(&mut self) {
            unreachable!(concat!("CameraWorld::free_views is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn update_cameras(&mut self) {
            unreachable!(concat!(
                "CameraWorld::update_cameras is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn draw_camera_effects(
            &mut self,
            list: &mut bt_render::gfx::display_list::DisplayList,
            pane: i32,
        ) {
            unreachable!(concat!(
                "CameraWorld::draw_camera_effects is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn update_shakes(&mut self) {
            unreachable!(concat!(
                "CameraWorld::update_shakes is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn reset_main_camera(&mut self) {
            unreachable!(concat!(
                "CameraWorld::reset_main_camera is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn fix_main_camera(&mut self, place: i32) {
            unreachable!(concat!(
                "CameraWorld::fix_main_camera is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn release_main_camera(&mut self) {
            unreachable!(concat!(
                "CameraWorld::release_main_camera is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn enter_camera_path(
            &mut self,
            node: crate::actors::framework::props::NodePropRef,
            marker: crate::actors::framework::markers::MarkerId,
        ) {
            unreachable!(concat!(
                "CameraWorld::enter_camera_path is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn leave_camera_path(
            &mut self,
            node: crate::actors::framework::props::NodePropRef,
            marker: crate::actors::framework::markers::MarkerId,
        ) {
            unreachable!(concat!(
                "CameraWorld::leave_camera_path is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn world_state_changed(
            &mut self,
            previous: crate::world::manager::WorldState,
            next: crate::world::manager::WorldState,
        ) {
            unreachable!(concat!(
                "CameraWorld::world_state_changed is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn start_cameras(&mut self, entrance: i32) {
            unreachable!(concat!(
                "CameraWorld::start_cameras is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn update_clip_planes(&mut self) {
            unreachable!(concat!(
                "CameraWorld::update_clip_planes is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn add_pane(&mut self) -> i32 {
            unreachable!(concat!("CameraWorld::add_pane is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn bind_slot(
            &mut self,
            slot: usize,
            quadrant: Option<usize>,
            pane: Option<i32>,
        ) -> Option<usize> {
            unreachable!(concat!("CameraWorld::bind_slot is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn show_slot_view(&mut self, slot: i32) {
            unreachable!(concat!(
                "CameraWorld::show_slot_view is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn release_slot(&mut self, slot: i32) {
            unreachable!(concat!("CameraWorld::release_slot is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn pane_of_quadrant(&mut self, quadrant: i32) -> i32 {
            unreachable!(concat!(
                "CameraWorld::pane_of_quadrant is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn view_camera(&mut self, slot: usize) -> Option<crate::subsystems::camera::CameraRef> {
            unreachable!(concat!("CameraWorld::view_camera is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn slot_view(&mut self, slot: usize) -> Option<bt_render::gfx::split_screen::ViewHandle> {
            unreachable!(concat!("CameraWorld::slot_view is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn pane_of_player(&mut self, slot: usize) -> i32 {
            unreachable!(concat!(
                "CameraWorld::pane_of_player is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn view_is_bound(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "CameraWorld::view_is_bound is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn player_view_position(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> bt_core::math::vec3::Vec3 {
            unreachable!(concat!(
                "CameraWorld::player_view_position is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn pane_count(&mut self) -> i32 {
            unreachable!(concat!("CameraWorld::pane_count is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn player_of_pane(&mut self, pane: i32) -> Option<crate::actors::player::PlayerSlot> {
            unreachable!(concat!(
                "CameraWorld::player_of_pane is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_main_camera_mode(
            &mut self,
            mode: crate::subsystems::camera::controller::ControllerMode,
        ) {
            unreachable!(concat!(
                "CameraWorld::set_main_camera_mode is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn update_main_camera_now(&mut self) {
            unreachable!(concat!(
                "CameraWorld::update_main_camera_now is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_camera_submerged(&mut self) -> bool {
            unreachable!(concat!(
                "CameraWorld::main_camera_submerged is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn create_node_database(&mut self) {
            unreachable!(concat!(
                "CameraWorld::create_node_database is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn create_node_database_from(&mut self, slot_count: i32) {
            unreachable!(concat!(
                "CameraWorld::create_node_database_from is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn forget_current_node(&mut self) {
            unreachable!(concat!(
                "CameraWorld::forget_current_node is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn free_node_database(&mut self) {
            unreachable!(concat!(
                "CameraWorld::free_node_database is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn reset_node_database(&mut self) {
            unreachable!(concat!(
                "CameraWorld::reset_node_database is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_node_kind(&mut self, node: i32, kind: i32) {
            unreachable!(concat!(
                "CameraWorld::set_node_kind is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn select_node(&mut self, node: i32) -> crate::subsystems::camera::nodes::NodeDataRef {
            unreachable!(concat!("CameraWorld::select_node is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn node_kind(&mut self, node: i32) -> u8 {
            unreachable!(concat!("CameraWorld::node_kind is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn apply_camera(&mut self, camera: crate::subsystems::camera::CameraRef) {
            unreachable!(concat!("CameraWorld::apply_camera is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn camera_pose(
            &mut self,
            camera: crate::subsystems::camera::CameraRef,
        ) -> (bt_core::math::vec3::Vec3, bt_core::math::vec3::Vec3) {
            unreachable!(concat!("CameraWorld::camera_pose is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn set_camera_pose(
            &mut self,
            camera: crate::subsystems::camera::CameraRef,
            position: &bt_core::math::vec3::Vec3,
            rotation: &bt_core::math::vec3::Vec3,
        ) {
            unreachable!(concat!(
                "CameraWorld::set_camera_pose is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn has_pod(&mut self, camera: crate::subsystems::camera::CameraRef) -> bool {
            unreachable!(concat!("CameraWorld::has_pod is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn player_camera(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> Option<crate::subsystems::camera::CameraRef> {
            unreachable!(concat!(
                "CameraWorld::player_camera is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn queue_camera_placement(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            position: &bt_core::math::vec3::Vec3,
            rotation: &bt_core::math::vec3::Vec3,
        ) {
            unreachable!(concat!(
                "CameraWorld::queue_camera_placement is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn queue_camera_place(
            &mut self,
            camera: crate::subsystems::camera::CameraRef,
            position: &bt_core::math::vec3::Vec3,
            rotation: &bt_core::math::vec3::Vec3,
        ) {
            unreachable!(concat!(
                "CameraWorld::queue_camera_place is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn queue_camera_turn(&mut self, camera: crate::subsystems::camera::CameraRef, yaw: f32) {
            unreachable!(concat!(
                "CameraWorld::queue_camera_turn is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_camera_mode(
            &mut self,
            camera: crate::subsystems::camera::CameraRef,
            mode: crate::subsystems::camera::controller::ControllerMode,
        ) {
            unreachable!(concat!(
                "CameraWorld::set_camera_mode is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn reset_player_camera(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            tracker: &mut crate::subsystems::camera::region_tracker::RegionTracker,
            control: &mut crate::subsystems::camera::player_control::PlayerCameraControl,
        ) {
            unreachable!(concat!(
                "CameraWorld::reset_player_camera is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn update_player_camera(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            tracker: &mut crate::subsystems::camera::region_tracker::RegionTracker,
            control: &mut crate::subsystems::camera::player_control::PlayerCameraControl,
        ) {
            unreachable!(concat!(
                "CameraWorld::update_player_camera is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn dynamic_camera_of(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> Option<crate::subsystems::camera::CameraRef> {
            unreachable!(concat!(
                "CameraWorld::dynamic_camera_of is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn select_map_camera_settings(&mut self) {
            unreachable!(concat!(
                "CameraWorld::select_map_camera_settings is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn init_shakes(&mut self) {
            unreachable!(concat!("CameraWorld::init_shakes is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn stop_all_shakes(&mut self) {
            unreachable!(concat!(
                "CameraWorld::stop_all_shakes is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn start_shake(
            &mut self,
            axis: crate::subsystems::camera::shakes::ShakeAxis,
            amplitude: f32,
            decay: f32,
        ) -> crate::subsystems::camera::shakes::ShakeRef {
            unreachable!(concat!("CameraWorld::start_shake is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn start_shake_at(
            &mut self,
            axis: crate::subsystems::camera::shakes::ShakeAxis,
            amplitude: f32,
            decay: f32,
            position: &bt_core::math::vec3::Vec3,
        ) -> crate::subsystems::camera::shakes::ShakeRef {
            unreachable!(concat!(
                "CameraWorld::start_shake_at is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn stop_shake(&mut self, shake: crate::subsystems::camera::shakes::ShakeRef) {
            unreachable!(concat!("CameraWorld::stop_shake is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn set_shake_range(
            &mut self,
            shake: crate::subsystems::camera::shakes::ShakeRef,
            near: f32,
            far: f32,
        ) {
            unreachable!(concat!(
                "CameraWorld::set_shake_range is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_shake_amplitude(
            &mut self,
            shake: crate::subsystems::camera::shakes::ShakeRef,
            amplitude: f32,
        ) {
            unreachable!(concat!(
                "CameraWorld::set_shake_amplitude is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_shake_decay(
            &mut self,
            shake: crate::subsystems::camera::shakes::ShakeRef,
            decay: f32,
        ) {
            unreachable!(concat!(
                "CameraWorld::set_shake_decay is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_zoom_scales(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            flat: f32,
            height: f32,
        ) {
            unreachable!(concat!(
                "CameraWorld::set_zoom_scales is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn player_pane(&mut self, player: crate::actors::player::PlayerSlot) -> i32 {
            unreachable!(concat!("CameraWorld::player_pane is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn player_first_person_view(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> Option<bt_render::gfx::split_screen::ViewHandle> {
            unreachable!(concat!(
                "CameraWorld::player_first_person_view is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn player_camera_submerged(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "CameraWorld::player_camera_submerged is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn run_camera_mode(
            &mut self,
            camera: crate::subsystems::camera::CameraRef,
            mode: crate::subsystems::camera::dynamic::DynamicMode,
            hook: crate::subsystems::camera::dynamic::ModeHook,
        ) {
            unreachable!(concat!(
                "CameraWorld::run_camera_mode is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_up_first_person(&mut self, camera: crate::subsystems::camera::CameraRef) {
            unreachable!(concat!(
                "CameraWorld::set_up_first_person is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn apply_first_person(
            &mut self,
            camera: crate::subsystems::camera::CameraRef,
            position: &mut bt_core::math::vec3::Vec3,
            rotation: &mut bt_core::math::vec3::Vec3,
        ) {
            unreachable!(concat!(
                "CameraWorld::apply_first_person is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_first_person_state(
            &mut self,
            camera: crate::subsystems::camera::CameraRef,
            state: crate::subsystems::camera::FirstPersonState,
        ) {
            unreachable!(concat!(
                "CameraWorld::set_first_person_state is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_first_person_position(
            &mut self,
            camera: crate::subsystems::camera::CameraRef,
            position: &bt_core::math::vec3::Vec3,
        ) {
            unreachable!(concat!(
                "CameraWorld::set_first_person_position is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_first_person_angles(
            &mut self,
            camera: crate::subsystems::camera::CameraRef,
            angles: &bt_core::math::vec3::Vec3,
        ) {
            unreachable!(concat!(
                "CameraWorld::set_first_person_angles is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn first_person_state(
            &mut self,
            camera: crate::subsystems::camera::CameraRef,
        ) -> crate::subsystems::camera::FirstPersonState {
            unreachable!(concat!(
                "CameraWorld::first_person_state is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn first_person_pose(
            &mut self,
            camera: crate::subsystems::camera::CameraRef,
        ) -> (bt_core::math::vec3::Vec3, bt_core::math::vec3::Vec3) {
            unreachable!(concat!(
                "CameraWorld::first_person_pose is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn apply_fixed_view(&mut self, camera: crate::subsystems::camera::CameraRef) {
            unreachable!(concat!(
                "CameraWorld::apply_fixed_view is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn release_fixed_camera(&mut self, camera: crate::subsystems::camera::CameraRef) {
            unreachable!(concat!(
                "CameraWorld::release_fixed_camera is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn fixed_view_look_at(
            &mut self,
            camera: crate::subsystems::camera::CameraRef,
            target: &bt_core::math::vec3::Vec3,
        ) {
            unreachable!(concat!(
                "CameraWorld::fixed_view_look_at is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_up_spline(&mut self, camera: crate::subsystems::camera::CameraRef) {
            unreachable!(concat!(
                "CameraWorld::set_up_spline is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn leave_spline_path(&mut self, camera: crate::subsystems::camera::CameraRef) {
            unreachable!(concat!(
                "CameraWorld::leave_spline_path is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn enter_spline_path(
            &mut self,
            camera: crate::subsystems::camera::CameraRef,
            node: crate::actors::framework::props::NodePropRef,
        ) {
            unreachable!(concat!(
                "CameraWorld::enter_spline_path is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn spline_finished(&mut self, camera: crate::subsystems::camera::CameraRef) -> bool {
            unreachable!(concat!(
                "CameraWorld::spline_finished is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn update_string_distance(&mut self, camera: crate::subsystems::camera::CameraRef) {
            unreachable!(concat!(
                "CameraWorld::update_string_distance is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_target_mode_words(
            &mut self,
            camera: crate::subsystems::camera::CameraRef,
            point: &bt_core::math::vec3::Vec3,
            blend: f32,
        ) {
            unreachable!(concat!(
                "CameraWorld::set_target_mode_words is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn update_waypoint(&mut self, camera: crate::subsystems::camera::CameraRef) {
            unreachable!(concat!(
                "CameraWorld::update_waypoint is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn start_dolly(&mut self, camera: crate::subsystems::camera::CameraRef, volume: i32) {
            unreachable!(concat!("CameraWorld::start_dolly is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn start_fixed_position(
            &mut self,
            camera: crate::subsystems::camera::CameraRef,
            volume: i32,
        ) {
            unreachable!(concat!(
                "CameraWorld::start_fixed_position is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn start_spiral(&mut self, camera: crate::subsystems::camera::CameraRef, volume: i32) {
            unreachable!(concat!("CameraWorld::start_spiral is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn create_database(&mut self, slot_count: i32) {
            unreachable!(concat!(
                "CameraWorld::create_database is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn free_database(&mut self) {
            unreachable!(concat!(
                "CameraWorld::free_database is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn insert_node(&mut self, kind: i32, slot: i32) -> bool {
            unreachable!(concat!("CameraWorld::insert_node is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn node_position(&mut self) -> Option<bt_core::math::vec3::Vec3> {
            unreachable!(concat!(
                "CameraWorld::node_position is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn node_rotation(&mut self) -> Option<bt_core::math::vec3::Vec3> {
            unreachable!(concat!(
                "CameraWorld::node_rotation is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn node_pitch_range(&mut self) -> Option<i32> {
            unreachable!(concat!(
                "CameraWorld::node_pitch_range is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn node_number(&mut self) -> Option<i32> {
            unreachable!(concat!("CameraWorld::node_number is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn node_zoom_level(&mut self) -> Option<i32> {
            unreachable!(concat!(
                "CameraWorld::node_zoom_level is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn node_has_flags(&mut self, mask: crate::subsystems::camera::NodeFlags) -> Option<bool> {
            unreachable!(concat!(
                "CameraWorld::node_has_flags is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn node_roll_factor(&mut self) -> Option<f32> {
            unreachable!(concat!(
                "CameraWorld::node_roll_factor is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn node_sway_amount(&mut self) -> Option<i32> {
            unreachable!(concat!(
                "CameraWorld::node_sway_amount is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn reset_player_camera_from_view(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "CameraWorld::reset_player_camera_from_view is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_player_dynamic_mode(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            mode: crate::subsystems::camera::dynamic::DynamicMode,
        ) {
            unreachable!(concat!(
                "CameraWorld::set_player_dynamic_mode is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_player_dynamic_active(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            active: u8,
        ) {
            unreachable!(concat!(
                "CameraWorld::set_player_dynamic_active is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_player_dynamic_position(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            position: &bt_core::math::vec3::Vec3,
        ) {
            unreachable!(concat!(
                "CameraWorld::set_player_dynamic_position is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_player_dynamic_rotation(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            rotation: &bt_core::math::vec3::Vec3,
        ) {
            unreachable!(concat!(
                "CameraWorld::set_player_dynamic_rotation is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn deflect_player_camera(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            centre: &bt_core::math::vec3::Vec3,
            top: f32,
            bottom: f32,
            radius: f32,
        ) {
            unreachable!(concat!(
                "CameraWorld::deflect_player_camera is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn deflect_player_camera_from_sphere(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            centre: &bt_core::math::vec3::Vec3,
            height: f32,
            radius: f32,
        ) {
            unreachable!(concat!(
                "CameraWorld::deflect_player_camera_from_sphere is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn create_pod(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> Box<crate::subsystems::camera::controller::Pod> {
            unreachable!(concat!("CameraWorld::create_pod is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn free_pod(&mut self, camera: crate::subsystems::camera::CameraRef) {
            unreachable!(concat!("CameraWorld::free_pod is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn update_pod(&mut self, camera: crate::subsystems::camera::CameraRef) {
            unreachable!(concat!("CameraWorld::update_pod is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn find_camera_start(&mut self, entrance: i32) -> bool {
            unreachable!(concat!(
                "CameraWorld::find_camera_start is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn load_camera_nodes(&mut self, file: &mut bt_assets::level::stream::Reader) {
            unreachable!(concat!(
                "CameraWorld::load_camera_nodes is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_death_camera_height(
            &mut self,
            camera: Option<crate::subsystems::camera::CameraRef>,
            height: f32,
        ) {
            unreachable!(concat!(
                "CameraWorld::set_death_camera_height is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_dive_camera_direction(
            &mut self,
            camera: Option<crate::subsystems::camera::CameraRef>,
            direction: &bt_core::math::vec3::Vec3,
        ) {
            unreachable!(concat!(
                "CameraWorld::set_dive_camera_direction is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn fly_camera_hook_4(
            &mut self,
            camera: Option<crate::subsystems::camera::CameraRef>,
            first: f32,
            second: f32,
            third: f32,
        ) {
            unreachable!(concat!(
                "CameraWorld::fly_camera_hook_4 is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn fly_camera_hook_5(
            &mut self,
            camera: Option<crate::subsystems::camera::CameraRef>,
            flag: i32,
        ) {
            unreachable!(concat!(
                "CameraWorld::fly_camera_hook_5 is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn begin_first_person_view(
            &mut self,
            camera: Option<crate::subsystems::camera::CameraRef>,
        ) {
            unreachable!(concat!(
                "CameraWorld::begin_first_person_view is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_first_person_smooth(
            &mut self,
            camera: Option<crate::subsystems::camera::CameraRef>,
            smooth: u8,
        ) {
            unreachable!(concat!(
                "CameraWorld::set_first_person_smooth is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn first_person_angles(
            &mut self,
            camera: Option<crate::subsystems::camera::CameraRef>,
        ) -> bt_core::math::vec3::Vec3 {
            unreachable!(concat!(
                "CameraWorld::first_person_angles is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn first_person_timer(
            &mut self,
            camera: Option<crate::subsystems::camera::CameraRef>,
        ) -> f32 {
            unreachable!(concat!(
                "CameraWorld::first_person_timer is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_first_person_timer(
            &mut self,
            camera: Option<crate::subsystems::camera::CameraRef>,
            timer: f32,
        ) {
            unreachable!(concat!(
                "CameraWorld::set_first_person_timer is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn look_from_player_at(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            position: &bt_core::math::vec3::Vec3,
        ) {
            unreachable!(concat!(
                "CameraWorld::look_from_player_at is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn queue_player_camera_turn(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            yaw: f32,
        ) {
            unreachable!(concat!(
                "CameraWorld::queue_player_camera_turn is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn player_camera_pose(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> (bt_core::math::vec3::Vec3, bt_core::math::vec3::Vec3) {
            unreachable!(concat!(
                "CameraWorld::player_camera_pose is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_enter_pod_with_node_camera(
            &mut self,
            track: Option<crate::actors::framework::markers::MarkerId>,
            target: Option<crate::actors::framework::markers::MarkerId>,
            node: i32,
            flags: crate::subsystems::camera::pod::PodFlags,
        ) -> bool {
            unreachable!(concat!(
                "CameraWorld::main_enter_pod_with_node_camera is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn start_fixed_camera(
            &mut self,
            place: i32,
            target: i32,
            argument: i32,
            flags: u32,
        ) -> bool {
            unreachable!(concat!(
                "CameraWorld::start_fixed_camera is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_release_pod(&mut self, keep_view: bool) -> i32 {
            unreachable!(concat!(
                "CameraWorld::main_release_pod is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_node_camera_passed(&mut self, mark: f32) -> bool {
            unreachable!(concat!(
                "CameraWorld::main_node_camera_passed is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn enter_pod(&mut self, target: i32, kind: i32, flags: u32) -> bool {
            unreachable!(concat!("CameraWorld::enter_pod is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn leave_pod(&mut self, keep: bool) -> i32 {
            unreachable!(concat!("CameraWorld::leave_pod is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn main_pod_owner(&mut self) -> i32 {
            unreachable!(concat!(
                "CameraWorld::main_pod_owner is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_pod_flags(&mut self, flags: u32) {
            unreachable!(concat!(
                "CameraWorld::set_pod_flags is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_set_pod_camera_kind(
            &mut self,
            kind: crate::subsystems::camera::pod::PodCameraKind,
        ) {
            unreachable!(concat!(
                "CameraWorld::main_set_pod_camera_kind is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn message_pod_target(
            &mut self,
            message: crate::actors::framework::messages::Message,
            argument: i32,
            reply: crate::subsystems::camera::pod::PodReply,
        ) -> i32 {
            unreachable!(concat!(
                "CameraWorld::message_pod_target is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_set_dialog_shot(&mut self, shot: i32, variant: i32) {
            unreachable!(concat!(
                "CameraWorld::main_set_dialog_shot is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_set_dialog_participant_box(&mut self, participant: i32, bounds: &[f32; 4]) {
            unreachable!(concat!(
                "CameraWorld::main_set_dialog_participant_box is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_set_dialog_participant_position(
            &mut self,
            participant: i32,
            position: &bt_core::math::vec3::Vec3,
        ) {
            unreachable!(concat!(
                "CameraWorld::main_set_dialog_participant_position is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_set_dialog_participant_rotation(
            &mut self,
            participant: i32,
            rotation: &bt_core::math::vec3::Vec3,
        ) {
            unreachable!(concat!(
                "CameraWorld::main_set_dialog_participant_rotation is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn dialog_shot_matches(&mut self, shot: i32, mode: i32, query: i32) -> bool {
            unreachable!(concat!(
                "CameraWorld::dialog_shot_matches is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn dialog_shot_is_close_up(&mut self, packed: u32) -> bool {
            unreachable!(concat!(
                "CameraWorld::dialog_shot_is_close_up is not called by ",
                $who
            ))
        }
    };
}

#[allow(unused_macros)]
macro_rules! k0d_view_world_stubs {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn camera_forward(&mut self) -> bt_core::math::vec3::Vec3 {
            unreachable!(concat!("ViewWorld::camera_forward is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn clip_range(&mut self) -> (f32, f32) {
            unreachable!(concat!("ViewWorld::clip_range is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn set_clip_range(&mut self, near: f32, far: f32) {
            unreachable!(concat!("ViewWorld::set_clip_range is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn view_scale(&mut self) -> f32 {
            unreachable!(concat!("ViewWorld::view_scale is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn box_is_visible(
            &mut self,
            low: &bt_core::math::vec3::Vec3,
            high: &bt_core::math::vec3::Vec3,
        ) -> bool {
            unreachable!(concat!("ViewWorld::box_is_visible is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn load_perspective(&mut self, list: &mut bt_render::gfx::display_list::DisplayList) {
            unreachable!(concat!(
                "ViewWorld::load_perspective is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_camera_position(&mut self, x: f32, y: f32, z: f32) {
            unreachable!(concat!(
                "ViewWorld::set_camera_position is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_camera_rotation(&mut self, pitch: f32, yaw: f32, roll: f32) {
            unreachable!(concat!(
                "ViewWorld::set_camera_rotation is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn advance_camera(&mut self, distance: f32) {
            unreachable!(concat!("ViewWorld::advance_camera is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn rebuild_camera(&mut self) {
            unreachable!(concat!("ViewWorld::rebuild_camera is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn create_view(&mut self) -> bt_render::gfx::split_screen::ViewHandle {
            unreachable!(concat!("ViewWorld::create_view is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn free_view(&mut self, view: bt_render::gfx::split_screen::ViewHandle) {
            unreachable!(concat!("ViewWorld::free_view is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn advance_view(&mut self, view: bt_render::gfx::split_screen::ViewHandle, amount: f32) {
            unreachable!(concat!("ViewWorld::advance_view is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn set_view_position(
            &mut self,
            view: bt_render::gfx::split_screen::ViewHandle,
            position: &bt_core::math::vec3::Vec3,
        ) {
            unreachable!(concat!(
                "ViewWorld::set_view_position is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_view_rotation(
            &mut self,
            view: bt_render::gfx::split_screen::ViewHandle,
            rotation: &bt_core::math::vec3::Vec3,
        ) {
            unreachable!(concat!(
                "ViewWorld::set_view_rotation is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_view_pose(
            &mut self,
            view: bt_render::gfx::split_screen::ViewHandle,
            position: &bt_core::math::vec3::Vec3,
            rotation: &bt_core::math::vec3::Vec3,
        ) {
            unreachable!(concat!("ViewWorld::set_view_pose is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn set_view_clip_range(
            &mut self,
            view: bt_render::gfx::split_screen::ViewHandle,
            near: f32,
            far: f32,
        ) {
            unreachable!(concat!(
                "ViewWorld::set_view_clip_range is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn view_position(
            &mut self,
            view: bt_render::gfx::split_screen::ViewHandle,
        ) -> bt_core::math::vec3::Vec3 {
            unreachable!(concat!("ViewWorld::view_position is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn view_pose(
            &mut self,
            view: bt_render::gfx::split_screen::ViewHandle,
        ) -> (bt_core::math::vec3::Vec3, bt_core::math::vec3::Vec3) {
            unreachable!(concat!("ViewWorld::view_pose is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn view_position_and_forward(
            &mut self,
            view: bt_render::gfx::split_screen::ViewHandle,
        ) -> (bt_core::math::vec3::Vec3, bt_core::math::vec3::Vec3) {
            unreachable!(concat!(
                "ViewWorld::view_position_and_forward is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn view_forward(
            &mut self,
            view: bt_render::gfx::split_screen::ViewHandle,
        ) -> bt_core::math::vec3::Vec3 {
            unreachable!(concat!("ViewWorld::view_forward is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn view_rotation(
            &mut self,
            view: bt_render::gfx::split_screen::ViewHandle,
        ) -> bt_core::math::vec3::Vec3 {
            unreachable!(concat!("ViewWorld::view_rotation is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn view_edge_ray(
            &mut self,
            view: bt_render::gfx::split_screen::ViewHandle,
            edge: i32,
        ) -> bt_core::math::vec3::Vec3 {
            unreachable!(concat!("ViewWorld::view_edge_ray is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn view_sphere_visible(
            &mut self,
            view: bt_render::gfx::split_screen::ViewHandle,
            centre: &bt_core::math::vec3::Vec3,
            radius: f32,
        ) -> bool {
            unreachable!(concat!(
                "ViewWorld::view_sphere_visible is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn rebuild_view(&mut self, view: bt_render::gfx::split_screen::ViewHandle) {
            unreachable!(concat!("ViewWorld::rebuild_view is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn copy_view(
            &mut self,
            to: bt_render::gfx::split_screen::ViewHandle,
            from: bt_render::gfx::split_screen::ViewHandle,
        ) {
            unreachable!(concat!("ViewWorld::copy_view is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn pane_zoom(&mut self, pane: i32) -> f32 {
            unreachable!(concat!("ViewWorld::pane_zoom is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn add_lens_shake(&mut self, pane: i32, first: f32, second: f32) {
            unreachable!(concat!("ViewWorld::add_lens_shake is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn view_camera_to_world(
            &mut self,
            view: bt_render::gfx::split_screen::ViewHandle,
        ) -> bt_core::math::matrix::Mat4 {
            unreachable!(concat!(
                "ViewWorld::view_camera_to_world is not called by ",
                $who
            ))
        }
    };
}

/// The methods of `OcclusionWorld` (step K0-D-b).
#[allow(unused_macros)]
macro_rules! k0d_occlusion_world_stubs {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn register_probe(&mut self, mode: bt_render::occlusion::ProbeMode) -> u8 {
            unreachable!(concat!(
                "OcclusionWorld::register_probe is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_probe_tolerance(&mut self, handle: u8, tolerance: f32) {
            unreachable!(concat!(
                "OcclusionWorld::set_probe_tolerance is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn unregister_probe(&mut self, handle: u8) {
            unreachable!(concat!(
                "OcclusionWorld::unregister_probe is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_probe_position(&mut self, handle: u8, position: &bt_core::math::vec3::Vec3) {
            unreachable!(concat!(
                "OcclusionWorld::set_probe_position is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn probe_visibility(&mut self, handle: u8, pane: i32) -> bt_render::occlusion::ProbeResult {
            unreachable!(concat!(
                "OcclusionWorld::probe_visibility is not called by ",
                $who
            ))
        }
    };
}

/// The methods of `UnderwaterWorld` (step K0-D-b).
#[allow(unused_macros)]
macro_rules! k0d_underwater_world_stubs {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn draw_underwater_tint(
            &mut self,
            list: &mut bt_render::gfx::display_list::DisplayList,
            view: &bt_render::effects::underwater::UnderwaterView,
        ) {
            unreachable!(concat!(
                "UnderwaterWorld::draw_underwater_tint is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn wobble_underwater(&mut self, view: &mut bt_render::effects::underwater::UnderwaterView) {
            unreachable!(concat!(
                "UnderwaterWorld::wobble_underwater is not called by ",
                $who
            ))
        }
    };
}

/// The methods of `ScreenEffectWorld` (step K0-D-b).
#[allow(unused_macros)]
macro_rules! k0d_screen_effect_world_stubs {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn emit_fog(&mut self, list: &mut bt_render::gfx::display_list::DisplayList) {
            unreachable!(concat!(
                "ScreenEffectWorld::emit_fog is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_up_reflection(&mut self, list: &mut bt_render::gfx::display_list::DisplayList) {
            unreachable!(concat!(
                "ScreenEffectWorld::set_up_reflection is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn draw_reflection(&mut self, list: &mut bt_render::gfx::display_list::DisplayList) {
            unreachable!(concat!(
                "ScreenEffectWorld::draw_reflection is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn has_screen_flashes(&self) -> bool {
            unreachable!(concat!(
                "ScreenEffectWorld::has_screen_flashes is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn draw_screen_flashes(&mut self, list: &mut bt_render::gfx::display_list::DisplayList) {
            unreachable!(concat!(
                "ScreenEffectWorld::draw_screen_flashes is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn transition_finished(&mut self) -> bool {
            unreachable!(concat!(
                "ScreenEffectWorld::transition_finished is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn transition_covers_screen(&mut self) -> bool {
            unreachable!(concat!(
                "ScreenEffectWorld::transition_covers_screen is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn start_exit_transition(&mut self) {
            unreachable!(concat!(
                "ScreenEffectWorld::start_exit_transition is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn start_listed_transition(&mut self, entry: i32) {
            unreachable!(concat!(
                "ScreenEffectWorld::start_listed_transition is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn mirror_is_reflecting(&mut self) -> bool {
            unreachable!(concat!(
                "ScreenEffectWorld::mirror_is_reflecting is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn mirror_reflect(
            &mut self,
            point: &bt_core::math::vec3::Vec3,
        ) -> bt_core::math::vec3::Vec3 {
            unreachable!(concat!(
                "ScreenEffectWorld::mirror_reflect is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_transition_active(&mut self) -> bool {
            unreachable!(concat!(
                "ScreenEffectWorld::main_transition_active is not called by ",
                $who
            ))
        }
    };
}

#[allow(unused_macros)]
macro_rules! k0d_progress_world_stubs {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn replace_progress_flag(
            &mut self,
            flag: crate::subsystems::progress::GameFlag,
            on: bool,
        ) -> bool {
            unreachable!(concat!(
                "ProgressWorld::replace_progress_flag is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn update_play_time(&mut self) {
            unreachable!(concat!(
                "ProgressWorld::update_play_time is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn store_progress_flag(&mut self, flag: crate::subsystems::progress::GameFlag, value: i32) {
            unreachable!(concat!(
                "ProgressWorld::store_progress_flag is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn progress_counter(
            &mut self,
            first: crate::subsystems::progress::GameFlag,
            bits: i32,
        ) -> i32 {
            unreachable!(concat!(
                "ProgressWorld::progress_counter is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_progress_counter(
            &mut self,
            first: crate::subsystems::progress::GameFlag,
            value: i32,
            bits: i32,
        ) {
            unreachable!(concat!(
                "ProgressWorld::set_progress_counter is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn increment_progress_counter(
            &mut self,
            first: crate::subsystems::progress::GameFlag,
            bits: i32,
        ) -> i32 {
            unreachable!(concat!(
                "ProgressWorld::increment_progress_counter is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn count_progress_flags(
            &mut self,
            first: crate::subsystems::progress::GameFlag,
            count: i32,
        ) -> i32 {
            unreachable!(concat!(
                "ProgressWorld::count_progress_flags is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn ability_learned(&mut self, ability: crate::actors::player::AbilityId) -> bool {
            unreachable!(concat!(
                "ProgressWorld::ability_learned is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn ability_used(&mut self, ability: crate::actors::player::AbilityId) -> bool {
            unreachable!(concat!(
                "ProgressWorld::ability_used is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn use_ability(&mut self, ability: crate::actors::player::AbilityId) {
            unreachable!(concat!(
                "ProgressWorld::use_ability is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn learn_ability_announced(
            &mut self,
            ability: crate::actors::player::AbilityId,
            learned: i32,
        ) {
            unreachable!(concat!(
                "ProgressWorld::learn_ability_announced is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_ability_learned(&mut self, ability: crate::actors::player::AbilityId, learned: i32) {
            unreachable!(concat!(
                "ProgressWorld::set_ability_learned is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_ability_used(&mut self, ability: crate::actors::player::AbilityId, used: i32) {
            unreachable!(concat!(
                "ProgressWorld::set_ability_used is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn save_settings_if_changed(&mut self) -> i32 {
            unreachable!(concat!(
                "ProgressWorld::save_settings_if_changed is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn widescreen_enabled(&mut self) -> bool {
            unreachable!(concat!(
                "ProgressWorld::widescreen_enabled is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn abilities_hook(&mut self) {
            unreachable!(concat!(
                "ProgressWorld::abilities_hook is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn progress_word(&mut self) -> i32 {
            unreachable!(concat!(
                "ProgressWorld::progress_word is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_progress_word(&mut self, word: i32) {
            unreachable!(concat!(
                "ProgressWorld::set_progress_word is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn saved_flag(
            &mut self,
            save: &[u8],
            flag: crate::subsystems::progress::GameFlag,
        ) -> Option<bool> {
            unreachable!(concat!("ProgressWorld::saved_flag is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn saved_total_time(&mut self, save: &[u8]) -> Option<i32> {
            unreachable!(concat!(
                "ProgressWorld::saved_total_time is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn saved_level_time(
            &mut self,
            save: &[u8],
            level: crate::world::manager::LevelId,
        ) -> Option<i32> {
            unreachable!(concat!(
                "ProgressWorld::saved_level_time is not called by ",
                $who
            ))
        }
    };
}

#[allow(unused_macros)]
macro_rules! k0d_ui_world_stubs {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn update_health_display(&mut self) {
            unreachable!(concat!(
                "UiWorld::update_health_display is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn update_counters(&mut self) {
            unreachable!(concat!("UiWorld::update_counters is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn update_counter_slots(&mut self) {
            unreachable!(concat!(
                "UiWorld::update_counter_slots is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn show_counter(&mut self, item: crate::subsystems::ui::HudItem, value: u32, extra: u32) {
            unreachable!(concat!("UiWorld::show_counter is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn hide_counter(&mut self, item: crate::subsystems::ui::HudItem) -> bool {
            unreachable!(concat!("UiWorld::hide_counter is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn reset_health_display(&mut self) {
            unreachable!(concat!(
                "UiWorld::reset_health_display is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn note_level_entered(&mut self) {
            unreachable!(concat!(
                "UiWorld::note_level_entered is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn prepare_health_display(&mut self, map: crate::world::manager::MapId) {
            unreachable!(concat!(
                "UiWorld::prepare_health_display is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_health_display(&mut self, show: i32) {
            unreachable!(concat!(
                "UiWorld::set_health_display is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn request_transformation_change(&mut self, transformation: u32) {
            unreachable!(concat!(
                "UiWorld::request_transformation_change is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn request_health_hide(&mut self) {
            unreachable!(concat!(
                "UiWorld::request_health_hide is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn transformation_change(&mut self) -> crate::subsystems::ui::TransformationChange {
            unreachable!(concat!(
                "UiWorld::transformation_change is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn hold_health_display(&mut self, hold: bool) {
            unreachable!(concat!(
                "UiWorld::hold_health_display is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn open_pause_menu(&mut self) {
            unreachable!(concat!("UiWorld::open_pause_menu is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn close_pause_menu(&mut self) {
            unreachable!(concat!("UiWorld::close_pause_menu is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn update_pause_menu(&mut self) -> i32 {
            unreachable!(concat!(
                "UiWorld::update_pause_menu is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn draw_pause_layer(&mut self, gfx: &mut bt_render::gfx::display_list::DisplayList) {
            unreachable!(concat!("UiWorld::draw_pause_layer is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn reset_pause_layer(&mut self) {
            unreachable!(concat!(
                "UiWorld::reset_pause_layer is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn pause_pressed(&mut self) -> bool {
            unreachable!(concat!("UiWorld::pause_pressed is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn reset_counters(&mut self) {
            unreachable!(concat!("UiWorld::reset_counters is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn set_counter(
            &mut self,
            item: crate::subsystems::ui::HudItem,
            value: i32,
            extra: i32,
        ) -> bool {
            unreachable!(concat!("UiWorld::set_counter is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn set_counter_style(&mut self, item: crate::subsystems::ui::HudItem, style: u8) {
            unreachable!(concat!(
                "UiWorld::set_counter_style is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_counter_now(&mut self, item: crate::subsystems::ui::HudItem, value: i32) {
            unreachable!(concat!("UiWorld::set_counter_now is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn counter_style(&mut self, item: crate::subsystems::ui::HudItem) -> u8 {
            unreachable!(concat!("UiWorld::counter_style is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn counter_slot(&mut self, item: crate::subsystems::ui::HudItem) -> Option<usize> {
            unreachable!(concat!("UiWorld::counter_slot is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn counter_settled(&mut self, item: crate::subsystems::ui::HudItem) -> bool {
            unreachable!(concat!("UiWorld::counter_settled is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn flash_counter(&mut self, item: crate::subsystems::ui::HudItem) -> bool {
            unreachable!(concat!("UiWorld::flash_counter is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn counter_variant(&mut self, item: crate::subsystems::ui::HudItem) -> u8 {
            unreachable!(concat!("UiWorld::counter_variant is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn reset_counter_slots(&mut self) {
            unreachable!(concat!(
                "UiWorld::reset_counter_slots is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn draw_counter_slots(&mut self, gfx: &mut bt_render::gfx::display_list::DisplayList) {
            unreachable!(concat!(
                "UiWorld::draw_counter_slots is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn free_counter_slots(&mut self) {
            unreachable!(concat!(
                "UiWorld::free_counter_slots is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn show_in_slot(&mut self, value: u32, slot: usize, style: i32, variant: u32) -> bool {
            unreachable!(concat!("UiWorld::show_in_slot is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn slide_out_slot(&mut self, slot: usize, style: i32) -> bool {
            unreachable!(concat!("UiWorld::slide_out_slot is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn slot_state(&mut self, slot: usize, style: i32) -> Option<bool> {
            unreachable!(concat!("UiWorld::slot_state is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn slot_settled(&mut self, slot: usize, style: i32) -> Option<bool> {
            unreachable!(concat!("UiWorld::slot_settled is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn set_slot_extra(&mut self, slot: usize, extra: i32) {
            unreachable!(concat!("UiWorld::set_slot_extra is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn set_slot_option(&mut self, slot: usize, value: i32) {
            unreachable!(concat!("UiWorld::set_slot_option is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn highlight_slot(&mut self, slot: usize) {
            unreachable!(concat!("UiWorld::highlight_slot is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn restyle_slot(&mut self, slot: usize, style: i32) -> bool {
            unreachable!(concat!("UiWorld::restyle_slot is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn new_pause_menu(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> Box<crate::subsystems::ui::PauseMenu> {
            unreachable!(concat!("UiWorld::new_pause_menu is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn free_pause_menu(&mut self) {
            unreachable!(concat!("UiWorld::free_pause_menu is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn run_pause_menu(&mut self) -> bool {
            unreachable!(concat!("UiWorld::run_pause_menu is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn draw_pause_menu(&mut self, gfx: &mut bt_render::gfx::display_list::DisplayList) {
            unreachable!(concat!("UiWorld::draw_pause_menu is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn new_infobar(
            &mut self,
            item: crate::subsystems::ui::InfobarItem,
            side: u8,
            style: crate::subsystems::ui::InfobarStyle,
        ) -> Box<crate::subsystems::ui::Infobar> {
            unreachable!(concat!("UiWorld::new_infobar is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn free_infobar(&mut self, infobar: Box<crate::subsystems::ui::Infobar>) {
            unreachable!(concat!("UiWorld::free_infobar is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn update_infobar(&mut self, infobar: &mut crate::subsystems::ui::Infobar) {
            unreachable!(concat!("UiWorld::update_infobar is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn show_infobar(&mut self, infobar: &mut crate::subsystems::ui::Infobar, shown: bool) {
            unreachable!(concat!("UiWorld::show_infobar is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn draw_infobar(
            &mut self,
            gfx: &mut bt_render::gfx::display_list::DisplayList,
            infobar: &mut crate::subsystems::ui::Infobar,
            x: i16,
            y: i16,
        ) {
            unreachable!(concat!("UiWorld::draw_infobar is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn set_infobar_style(&mut self, infobar: &mut crate::subsystems::ui::Infobar, style: i32) {
            unreachable!(concat!(
                "UiWorld::set_infobar_style is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_infobar_extra(&mut self, infobar: &mut crate::subsystems::ui::Infobar, extra: i32) {
            unreachable!(concat!(
                "UiWorld::set_infobar_extra is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_infobar_tint(&mut self, infobar: &mut crate::subsystems::ui::Infobar, tint: i32) {
            unreachable!(concat!("UiWorld::set_infobar_tint is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn swap_infobar_item(
            &mut self,
            infobar: &mut crate::subsystems::ui::Infobar,
            item: i32,
        ) -> bool {
            unreachable!(concat!(
                "UiWorld::swap_infobar_item is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_infobar_value(&mut self, infobar: &mut crate::subsystems::ui::Infobar, value: u32) {
            unreachable!(concat!(
                "UiWorld::set_infobar_value is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_infobar_max(&mut self, infobar: &mut crate::subsystems::ui::Infobar, max: i32) {
            unreachable!(concat!("UiWorld::set_infobar_max is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn infobar_item(&mut self, infobar: &crate::subsystems::ui::Infobar) -> i32 {
            unreachable!(concat!("UiWorld::infobar_item is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn infobar_is_hidden(&mut self, infobar: &crate::subsystems::ui::Infobar) -> bool {
            unreachable!(concat!(
                "UiWorld::infobar_is_hidden is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn infobar_is_shown(&mut self, infobar: &crate::subsystems::ui::Infobar) -> bool {
            unreachable!(concat!("UiWorld::infobar_is_shown is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn infobar_is_opening(&mut self, infobar: &crate::subsystems::ui::Infobar) -> bool {
            unreachable!(concat!(
                "UiWorld::infobar_is_opening is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn create_option_menu(
            &mut self,
            owner: crate::actors::framework::array::ActorIndex,
            block: i16,
            argument: i32,
            hook: Option<crate::subsystems::ui::option_menu::OptionMenuHook<Self>>,
            strings: i32,
        ) {
            unreachable!(concat!(
                "UiWorld::create_option_menu is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn destroy_option_menu(
            &mut self,
            owner: crate::actors::framework::array::ActorIndex,
            block: i16,
        ) {
            unreachable!(concat!(
                "UiWorld::destroy_option_menu is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn update_option_menu(
            &mut self,
            menu: &mut crate::subsystems::ui::option_menu::OptionMenu,
        ) {
            unreachable!(concat!(
                "UiWorld::update_option_menu is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn draw_option_menu(
            &mut self,
            menu: &mut crate::subsystems::ui::option_menu::OptionMenu,
            gfx: &mut bt_render::gfx::display_list::DisplayList,
        ) {
            unreachable!(concat!("UiWorld::draw_option_menu is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn set_title_portrait(
            &mut self,
            menu: &mut crate::subsystems::ui::option_menu::OptionMenu,
            portrait: i16,
        ) {
            unreachable!(concat!(
                "UiWorld::set_title_portrait is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn message_option_owner(
            &mut self,
            actor: crate::actors::framework::array::ActorIndex,
            reply: i32,
            index: i32,
            event: crate::subsystems::ui::option_menu::OptionEvent,
        ) {
            unreachable!(concat!(
                "UiWorld::message_option_owner is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn show_intro_text(
            &mut self,
            strings: u16,
            index: i16,
            timing: u8,
            placement: crate::subsystems::ui::intro_text::IntroPlacement,
        ) {
            unreachable!(concat!("UiWorld::show_intro_text is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn reset_dialog_picture_placement(&mut self) {
            unreachable!(concat!(
                "UiWorld::reset_dialog_picture_placement is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_dialog_picture_origin(&mut self, x: i32, y: i32) {
            unreachable!(concat!(
                "UiWorld::set_dialog_picture_origin is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_dialog_picture_scale(&mut self, scale: f32) {
            unreachable!(concat!(
                "UiWorld::set_dialog_picture_scale is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn draw_dialog_model(
            &mut self,
            gfx: &mut bt_render::gfx::display_list::DisplayList,
            width: f32,
            turns: i32,
            alpha: i32,
        ) {
            unreachable!(concat!(
                "UiWorld::draw_dialog_model is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn draw_dialog_sprite(
            &mut self,
            gfx: &mut bt_render::gfx::display_list::DisplayList,
            sprite: i32,
            frame: i32,
            dx: f32,
            dy: f32,
            alpha: i32,
            flip: bool,
        ) {
            unreachable!(concat!(
                "UiWorld::draw_dialog_sprite is not called by ",
                $who
            ))
        }
    };
}

#[allow(unused_macros)]
macro_rules! k0d_dialog_world_stubs {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn update_dialog(&mut self) {
            unreachable!(concat!(
                "DialogWorld::update_dialog is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn end_dialog_line(&mut self) {
            unreachable!(concat!(
                "DialogWorld::end_dialog_line is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn init_dialog(&mut self) {
            unreachable!(concat!("DialogWorld::init_dialog is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn free_dialog(&mut self) {
            unreachable!(concat!("DialogWorld::free_dialog is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn draw_dialog(&mut self, gfx: &mut bt_render::gfx::display_list::DisplayList) {
            unreachable!(concat!("DialogWorld::draw_dialog is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn set_dialog_camera(&mut self, shot: i16, argument: i32) {
            unreachable!(concat!(
                "DialogWorld::set_dialog_camera is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn start_script_dialog(
            &mut self,
            dialog: i32,
            first: i32,
            second: i32,
            third: i32,
            hook: Option<crate::subsystems::dialog::ScriptDialogHook<Self>>,
        ) -> i32 {
            unreachable!(concat!(
                "DialogWorld::start_script_dialog is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn start_dialog_without_choice(
            &mut self,
            dialog: i16,
            options: u32,
            camera_target: Option<&bt_core::math::vec3::Vec3>,
            owner: Option<crate::actors::framework::markers::MarkerId>,
            on_close: Option<crate::subsystems::dialog::DialogHook<Self>>,
            on_page: Option<crate::subsystems::dialog::DialogHook<Self>>,
            argument: i16,
        ) -> i32 {
            unreachable!(concat!(
                "DialogWorld::start_dialog_without_choice is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn current_dialog(&mut self) -> i16 {
            unreachable!(concat!(
                "DialogWorld::current_dialog is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn close_dialog(&mut self) {
            unreachable!(concat!("DialogWorld::close_dialog is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn next_dialog_page(&mut self) {
            unreachable!(concat!(
                "DialogWorld::next_dialog_page is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn previous_dialog_page(&mut self) {
            unreachable!(concat!(
                "DialogWorld::previous_dialog_page is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn dialog_side_bit(&mut self) -> bool {
            unreachable!(concat!(
                "DialogWorld::dialog_side_bit is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn clear_dialog_choice(&mut self) {
            unreachable!(concat!(
                "DialogWorld::clear_dialog_choice is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_result_line_guard(&mut self, value: u32) {
            unreachable!(concat!(
                "DialogWorld::set_result_line_guard is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn reset_dialog_line(&mut self) {
            unreachable!(concat!(
                "DialogWorld::reset_dialog_line is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn start_or_queue_dialog(
            &mut self,
            request: crate::subsystems::dialog::StartRequest<Self>,
        ) -> u32 {
            unreachable!(concat!(
                "DialogWorld::start_or_queue_dialog is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn start_next_queued_dialog(&mut self) {
            unreachable!(concat!(
                "DialogWorld::start_next_queued_dialog is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn close_conversation(&mut self) {
            unreachable!(concat!(
                "DialogWorld::close_conversation is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn start_scripted_dialog(
            &mut self,
            text: i32,
            first: i32,
            second: i32,
            third: i32,
            value_hook: Option<crate::subsystems::dialog::ScriptDialogHook<Self>>,
        ) -> u32 {
            unreachable!(concat!(
                "DialogWorld::start_scripted_dialog is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn conversation_box_status(
            &mut self,
            portrait: crate::subsystems::dialog::Portrait,
            status: crate::subsystems::dialog::ZoomboxStatus,
        ) {
            unreachable!(concat!(
                "DialogWorld::conversation_box_status is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn extra_box_status(
            &mut self,
            portrait: crate::subsystems::dialog::Portrait,
            status: crate::subsystems::dialog::ZoomboxStatus,
        ) {
            unreachable!(concat!(
                "DialogWorld::extra_box_status is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn enter_conversation_phase(
            &mut self,
            phase: crate::subsystems::dialog::ConversationPhase,
        ) {
            unreachable!(concat!(
                "DialogWorld::enter_conversation_phase is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn reset_conversation(&mut self) {
            unreachable!(concat!(
                "DialogWorld::reset_conversation is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn next_conversation_line(&mut self) {
            unreachable!(concat!(
                "DialogWorld::next_conversation_line is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn update_conversation_script(&mut self) {
            unreachable!(concat!(
                "DialogWorld::update_conversation_script is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn init_conversation(&mut self) {
            unreachable!(concat!(
                "DialogWorld::init_conversation is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn switch_dialog_shot(&mut self, code: crate::subsystems::dialog::ShotCode, flags: u32) {
            unreachable!(concat!(
                "DialogWorld::switch_dialog_shot is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn update_conversation_zoombox(
            &mut self,
            which: crate::subsystems::dialog::ConversationBox,
        ) {
            unreachable!(concat!(
                "DialogWorld::update_conversation_zoombox is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn draw_conversation_zoombox(
            &mut self,
            which: crate::subsystems::dialog::ConversationBox,
            gfx: &mut bt_render::gfx::display_list::DisplayList,
        ) {
            unreachable!(concat!(
                "DialogWorld::draw_conversation_zoombox is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_conversation_zoombox_y(
            &mut self,
            which: crate::subsystems::dialog::ConversationBox,
            y: i16,
        ) {
            unreachable!(concat!(
                "DialogWorld::set_conversation_zoombox_y is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn show_first_time_text(
            &mut self,
            flag: crate::subsystems::progress::GameFlag,
            argument: i32,
        ) -> bool {
            unreachable!(concat!(
                "DialogWorld::show_first_time_text is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn place_dialog_camera_at_player(&mut self) {
            unreachable!(concat!(
                "DialogWorld::place_dialog_camera_at_player is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn new_zoombox(
            &mut self,
            y: i32,
            portrait: crate::subsystems::dialog::Portrait,
            voice_mode: crate::subsystems::dialog::zoombox::VoiceMode,
            right_side: bool,
            listener: Option<crate::subsystems::dialog::zoombox::ZoomboxListener>,
        ) -> Box<crate::subsystems::dialog::Zoombox> {
            unreachable!(concat!("DialogWorld::new_zoombox is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn free_zoombox(&mut self, zoombox: Option<Box<crate::subsystems::dialog::Zoombox>>) {
            unreachable!(concat!("DialogWorld::free_zoombox is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn update_zoombox(&mut self, zoombox: &mut crate::subsystems::dialog::Zoombox) {
            unreachable!(concat!(
                "DialogWorld::update_zoombox is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn draw_zoombox(
            &mut self,
            zoombox: &mut crate::subsystems::dialog::Zoombox,
            gfx: &mut bt_render::gfx::display_list::DisplayList,
        ) {
            unreachable!(concat!("DialogWorld::draw_zoombox is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn set_zoombox_portrait(
            &mut self,
            zoombox: &mut crate::subsystems::dialog::Zoombox,
            portrait: i16,
        ) -> bool {
            unreachable!(concat!(
                "DialogWorld::set_zoombox_portrait is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn play_portrait_voice(&mut self, portrait: i32) {
            unreachable!(concat!(
                "DialogWorld::play_portrait_voice is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn portrait_asset(&mut self, portrait: i32) -> u16 {
            unreachable!(concat!(
                "DialogWorld::portrait_asset is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn has_portrait(&mut self, portrait: i32) -> bool {
            unreachable!(concat!("DialogWorld::has_portrait is not called by ", $who))
        }
    };
}

#[allow(unused_macros)]
macro_rules! k0d_cutscene_world_stubs {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn play_sound_later(&mut self, delay: f32, sound: i32, value: f32, extra: i32) {
            unreachable!(concat!(
                "CutsceneWorld::play_sound_later is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn play_positional_sound_later(
            &mut self,
            delay: f32,
            sound: crate::subsystems::cutscene::DelayedSound,
        ) {
            unreachable!(concat!(
                "CutsceneWorld::play_positional_sound_later is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn send_message_later(
            &mut self,
            delay: f32,
            marker: crate::actors::framework::markers::MarkerId,
            argument: i32,
        ) {
            unreachable!(concat!(
                "CutsceneWorld::send_message_later is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn start_music_later(&mut self, delay: f32, track: i32, volume: i32) {
            unreachable!(concat!(
                "CutsceneWorld::start_music_later is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn fade_music_later(&mut self, delay: f32, track: i32, target: i32, rate: i32) {
            unreachable!(concat!(
                "CutsceneWorld::fade_music_later is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn say_later(&mut self, delay: f32, line: crate::subsystems::cutscene::DelayedLine) {
            unreachable!(concat!("CutsceneWorld::say_later is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn return_to_parked_member(&mut self, member: i32) {
            unreachable!(concat!(
                "CutsceneWorld::return_to_parked_member is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn park_all_players(&mut self) {
            unreachable!(concat!(
                "CutsceneWorld::park_all_players is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn cutscene_hook(&mut self) {
            unreachable!(concat!(
                "CutsceneWorld::cutscene_hook is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn unpark_controlled_member(&mut self) {
            unreachable!(concat!(
                "CutsceneWorld::unpark_controlled_member is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn interrupt_all_players(&mut self, interrupt: u32) {
            unreachable!(concat!(
                "CutsceneWorld::interrupt_all_players is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn suppress_theme_hold(&mut self, suppress: bool) {
            unreachable!(concat!(
                "CutsceneWorld::suppress_theme_hold is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_cutscene_return_map(&mut self, map: crate::world::manager::MapId) {
            unreachable!(concat!(
                "CutsceneWorld::set_cutscene_return_map is not called by ",
                $who
            ))
        }

        #[allow(unused_variables)]
        fn start_intro_sync(&mut self, map: crate::world::manager::MapId) {
            unreachable!(concat!(
                "CutsceneWorld::start_intro_sync is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn wait_for_intro_sync(&mut self) {
            unreachable!(concat!(
                "CutsceneWorld::wait_for_intro_sync is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn start_cutscene(&mut self, cutscene_map: crate::world::manager::MapId, cutscene: i32) {
            unreachable!(concat!(
                "CutsceneWorld::start_cutscene is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn start_cutscene_keeping_music(
            &mut self,
            cutscene_map: crate::world::manager::MapId,
            return_map: Option<crate::world::manager::MapId>,
            cutscene: Option<i32>,
        ) {
            unreachable!(concat!(
                "CutsceneWorld::start_cutscene_keeping_music is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn reset_cutscene_director(&mut self) {
            unreachable!(concat!(
                "CutsceneWorld::reset_cutscene_director is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_cutscene_map(&mut self, map: crate::world::manager::MapId) {
            unreachable!(concat!(
                "CutsceneWorld::set_cutscene_map is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_cutscene_id(&mut self, cutscene: i32) {
            unreachable!(concat!(
                "CutsceneWorld::set_cutscene_id is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn request_cutscene_map(&mut self) {
            unreachable!(concat!(
                "CutsceneWorld::request_cutscene_map is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn end_cutscene(&mut self) {
            unreachable!(concat!(
                "CutsceneWorld::end_cutscene is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn clean_up_cutscene(&mut self) {
            unreachable!(concat!(
                "CutsceneWorld::clean_up_cutscene is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn begin_cutscene_play(&mut self) {
            unreachable!(concat!(
                "CutsceneWorld::begin_cutscene_play is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn scaled_frame_time(&mut self) -> f32 {
            unreachable!(concat!(
                "CutsceneWorld::scaled_frame_time is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_intro_speed_for(&mut self, map: crate::world::manager::MapId) {
            unreachable!(concat!(
                "CutsceneWorld::set_intro_speed_for is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn wait_for_intro_step(&mut self) {
            unreachable!(concat!(
                "CutsceneWorld::wait_for_intro_step is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn sequence_animation(&mut self, index: i32, suppress: bool) -> i32 {
            unreachable!(concat!(
                "CutsceneWorld::sequence_animation is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn sequence_flag(&mut self, sequence: i32) -> i32 {
            unreachable!(concat!(
                "CutsceneWorld::sequence_flag is not called by ",
                $who
            ))
        }
    };
}

#[allow(unused_macros)]
macro_rules! k0d_cheat_world_stubs {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn cheat_unlocked(&mut self, cheat: crate::subsystems::cheats::Cheat) -> bool {
            unreachable!(concat!(
                "CheatWorld::cheat_unlocked is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn cheat_disabled(&mut self, cheat: crate::subsystems::cheats::Cheat) -> bool {
            unreachable!(concat!(
                "CheatWorld::cheat_disabled is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn cheat_enterable(&mut self, cheat: crate::subsystems::cheats::Cheat) -> bool {
            unreachable!(concat!(
                "CheatWorld::cheat_enterable is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn cheat_not_disabled(&mut self, cheat: crate::subsystems::cheats::Cheat) -> bool {
            unreachable!(concat!(
                "CheatWorld::cheat_not_disabled is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn cheat_text(&mut self, cheat: crate::subsystems::cheats::Cheat) -> u16 {
            unreachable!(concat!("CheatWorld::cheat_text is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn apply_cheat_capacities(&mut self, enable: i32) {
            unreachable!(concat!(
                "CheatWorld::apply_cheat_capacities is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn unlock_cheat(&mut self, cheat: crate::subsystems::cheats::Cheat) {
            unreachable!(concat!("CheatWorld::unlock_cheat is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn disable_cheat(&mut self, cheat: crate::subsystems::cheats::Cheat) {
            unreachable!(concat!("CheatWorld::disable_cheat is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn set_cheat_active(&mut self, cheat: crate::subsystems::cheats::Cheat, on: i32) {
            unreachable!(concat!(
                "CheatWorld::set_cheat_active is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn code_chamber_hit(&mut self, hit: crate::actors::framework::markers::MarkerId) {
            unreachable!(concat!(
                "CheatWorld::code_chamber_hit is not called by ",
                $who
            ))
        }
    };
}

#[allow(unused_macros)]
macro_rules! k0d_prop_range_change_unreached {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn prop_range_change(
            &mut self,
            cube: crate::world::spatial::CubeRef,
            change: crate::actors::framework::world::PropChange,
        ) {
            unreachable!(concat!(
                "GridWorld::prop_range_change is not called by ",
                $who
            ))
        }
    };
}

#[allow(unused_macros)]
macro_rules! k0d_update_bounce_unreached {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn update_bounce(&mut self, actor: crate::actors::framework::array::ActorIndex) {
            unreachable!(concat!(
                "PhysicsWorld::update_bounce is not called by ",
                $who
            ))
        }
    };
}

#[allow(unused_macros)]
macro_rules! k0d_map_has_lens_flare_unreached {
    ($who:literal) => {
        fn map_has_lens_flare(&mut self) -> bool {
            unreachable!(concat!(
                "SceneWorld::map_has_lens_flare is not called by ",
                $who
            ))
        }
    };
}

/// The `PlayerWorld` methods that wave 4b's step `rest_effects` added (D-4b-5).
#[allow(unused_macros)]
macro_rules! unreached_player_effects {
    ($who:literal) => {};
}

/// The part of `unreached_player_effects` that moved to `MovementWorld` (4c K0-D: the split of `PlayerWorld`, INTERFACE §5.2.3).
#[allow(unused_macros)]
macro_rules! unreached_player_effects__movement_world {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn player_own_yaw(&mut self, player: crate::actors::player::PlayerSlot) -> f32 {
            unreachable!(concat!(
                "MovementWorld::player_own_yaw is not called by ",
                $who
            ))
        }
    };
}

/// The part of `unreached_player_effects` that moved to `PlayerCollisionWorld` (4c K0-D: the split of `PlayerWorld`, INTERFACE §5.2.3).
#[allow(unused_macros)]
macro_rules! unreached_player_effects__player_collision_world {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn water_height(&mut self, player: crate::actors::player::PlayerSlot) -> f32 {
            unreachable!(concat!(
                "PlayerCollisionWorld::water_height is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn water_found(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerCollisionWorld::water_found is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn water_flags(&mut self, slot: crate::actors::player::PlayerSlot) -> u32 {
            unreachable!(concat!(
                "PlayerCollisionWorld::water_flags is not called by ",
                $who
            ))
        }
    };
}

/// The part of `unreached_player_effects` that moved to `AppearanceWorld` (4c K0-D: the split of `PlayerWorld`, INTERFACE §5.2.3).
#[allow(unused_macros)]
macro_rules! unreached_player_effects__appearance_world {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn model_point(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            point: i32,
        ) -> bt_core::math::vec3::Vec3 {
            unreachable!(concat!(
                "AppearanceWorld::model_point is not called by ",
                $who
            ))
        }
    };
}

/// The `StateTableWorld` methods that no earlier macro of the player's stubs covers (4c K0-D: new methods of the split traits).
#[allow(unused_macros)]
macro_rules! k0d_state_table_world_stubs {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn state_hook(
            &mut self,
            state: crate::actors::player::PlayerStateId,
            script: crate::actors::player::StateScript,
        ) -> Option<crate::actors::player::StateHook<Self>> {
            unreachable!(concat!(
                "StateTableWorld::state_hook is not called by ",
                $who
            ))
        }
    };
}

/// The `PartyWorld` methods that no earlier macro of the player's stubs covers (4c K0-D: new methods of the split traits).
#[allow(unused_macros)]
macro_rules! k0d_party_world_stubs {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn unpark_player(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!("PartyWorld::unpark_player is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn party_byte_f9(&mut self) -> i32 {
            unreachable!(concat!("PartyWorld::party_byte_f9 is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn init_players(&mut self, count: i32) {
            unreachable!(concat!("PartyWorld::init_players is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn remove_all_players(&mut self) {
            unreachable!(concat!(
                "PartyWorld::remove_all_players is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn spawn_player(&mut self, controller: i32) -> crate::actors::player::PlayerSlot {
            unreachable!(concat!("PartyWorld::spawn_player is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn spawn_partner(
            &mut self,
            of: crate::actors::player::PlayerSlot,
        ) -> crate::actors::player::PlayerSlot {
            unreachable!(concat!("PartyWorld::spawn_partner is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn remove_player(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!("PartyWorld::remove_player is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn set_main_player(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "PartyWorld::set_main_player is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn duo_partner(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> crate::actors::player::PlayerSlot {
            unreachable!(concat!("PartyWorld::duo_partner is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn set_duo_state(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            state: crate::actors::player::DuoState,
        ) {
            unreachable!(concat!("PartyWorld::set_duo_state is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn split_off(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            how: crate::actors::player::party::duo::SplitOff,
            at: &bt_core::math::vec3::Vec3,
            yaw: f32,
        ) {
            unreachable!(concat!("PartyWorld::split_off is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn rejoin_after_mumbo(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "PartyWorld::rejoin_after_mumbo is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn member_died(&mut self) -> i32 {
            unreachable!(concat!("PartyWorld::member_died is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn set_entered_where_left(&mut self, value: i32) {
            unreachable!(concat!(
                "PartyWorld::set_entered_where_left is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn nearest_player(
            &mut self,
            point: &bt_core::math::vec3::Vec3,
        ) -> (crate::actors::player::PlayerSlot, bt_core::math::vec3::Vec3) {
            unreachable!(concat!(
                "PartyWorld::nearest_player is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn player_standing_on(
            &mut self,
            marker: crate::actors::framework::markers::MarkerId,
        ) -> crate::actors::player::PlayerSlot {
            unreachable!(concat!(
                "PartyWorld::player_standing_on is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn player_count(&mut self) -> i32 {
            unreachable!(concat!("PartyWorld::player_count is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn recall_clockwork_kazooie(&mut self) {
            unreachable!(concat!(
                "PartyWorld::recall_clockwork_kazooie is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn prepare_player_models(&mut self) {
            unreachable!(concat!(
                "PartyWorld::prepare_player_models is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn finish_player_models(&mut self) {
            unreachable!(concat!(
                "PartyWorld::finish_player_models is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn interrupt_all_players(&mut self) {
            unreachable!(concat!(
                "PartyWorld::interrupt_all_players is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn init_party(&mut self) {
            unreachable!(concat!("PartyWorld::init_party is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn free_party(&mut self) {
            unreachable!(concat!("PartyWorld::free_party is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn party_section_started(&mut self) {
            unreachable!(concat!(
                "PartyWorld::party_section_started is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn leave_at(
            &mut self,
            who: crate::actors::player::TransformationId,
            point: &bt_core::math::vec3::Vec3,
        ) {
            unreachable!(concat!("PartyWorld::leave_at is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn end_clockwork_kazooie(&mut self) {
            unreachable!(concat!(
                "PartyWorld::end_clockwork_kazooie is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn return_from_clockwork_kazooie(&mut self) {
            unreachable!(concat!(
                "PartyWorld::return_from_clockwork_kazooie is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn hand_back_from_clockwork_kazooie(&mut self) {
            unreachable!(concat!(
                "PartyWorld::hand_back_from_clockwork_kazooie is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn leave_clockwork_kazooie_cutscene(&mut self) {
            unreachable!(concat!(
                "PartyWorld::leave_clockwork_kazooie_cutscene is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn request_rejoin(&mut self) {
            unreachable!(concat!(
                "PartyWorld::request_rejoin is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn hand_back(&mut self, from: crate::actors::player::PlayerSlot, to: i32) {
            unreachable!(concat!("PartyWorld::hand_back is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn start_swap(&mut self) {
            unreachable!(concat!("PartyWorld::start_swap is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn request_regroup(&mut self) {
            unreachable!(concat!(
                "PartyWorld::request_regroup is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn detach_player(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!("PartyWorld::detach_player is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn reset_drone_walk(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "PartyWorld::reset_drone_walk is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn push_control_mask(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            mask: crate::actors::player::ControlMask,
        ) {
            unreachable!(concat!(
                "PartyWorld::push_control_mask is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn pop_control_mask(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "PartyWorld::pop_control_mask is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn floor_flags_of(&mut self, player: crate::actors::player::PlayerSlot) -> u32 {
            unreachable!(concat!(
                "PartyWorld::floor_flags_of is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn floor_height_of(&mut self, player: crate::actors::player::PlayerSlot) -> f32 {
            unreachable!(concat!(
                "PartyWorld::floor_height_of is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn rotation_of(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> bt_core::math::vec3::Vec3 {
            unreachable!(concat!("PartyWorld::rotation_of is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn height_of(&mut self, player: crate::actors::player::PlayerSlot) -> f32 {
            unreachable!(concat!("PartyWorld::height_of is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn set_state_timer(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            timer: crate::actors::player::PlayerStateTimerId,
            time: f32,
        ) {
            unreachable!(concat!(
                "PartyWorld::set_state_timer is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_vertical_velocity(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            velocity: f32,
        ) {
            unreachable!(concat!(
                "PartyWorld::set_vertical_velocity is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_physics_scale(&mut self, player: crate::actors::player::PlayerSlot, scale: f32) {
            unreachable!(concat!(
                "PartyWorld::set_physics_scale is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_lock_target(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            target: Option<&bt_core::math::vec3::Vec3>,
        ) {
            unreachable!(concat!(
                "PartyWorld::set_lock_target is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn restore_member_camera(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            who: crate::actors::player::TransformationId,
        ) {
            unreachable!(concat!(
                "PartyWorld::restore_member_camera is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_previous_main(&mut self, main: i32, transformation: i32) {
            unreachable!(concat!(
                "PartyWorld::set_previous_main is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn let_duo_rejoin(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "PartyWorld::let_duo_rejoin is not called by ",
                $who
            ))
        }
    };
}

/// The methods of `PartyWorld` that 4b declared (committed before K0-D); an impl of the trait that already exists has them.
#[allow(unused_macros)]
macro_rules! k0d_party_world_committed_stubs {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn slot_of_transformation(
            &mut self,
            transformation: crate::actors::player::TransformationId,
        ) -> crate::actors::player::PlayerSlot {
            unreachable!(concat!(
                "PartyWorld::slot_of_transformation is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn is_split_up(&mut self) -> bool {
            unreachable!(concat!("PartyWorld::is_split_up is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn place_parked_pair(&mut self) {
            unreachable!(concat!(
                "PartyWorld::place_parked_pair is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn parked_entrance(&mut self, who: crate::actors::player::TransformationId) -> u8 {
            unreachable!(concat!(
                "PartyWorld::parked_entrance is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn left_at(
            &mut self,
            who: crate::actors::player::TransformationId,
        ) -> (bt_core::math::vec3::Vec3, i32) {
            unreachable!(concat!("PartyWorld::left_at is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn set_party_byte_fd(&mut self, value: i32) {
            unreachable!(concat!(
                "PartyWorld::set_party_byte_fd is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn update_players(&mut self) {
            unreachable!(concat!(
                "PartyWorld::update_players is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn draw_players(&mut self, list: &mut bt_render::gfx::display_list::DisplayList) {
            unreachable!(concat!("PartyWorld::draw_players is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn draw_players_last(&mut self, list: &mut bt_render::gfx::display_list::DisplayList) {
            unreachable!(concat!(
                "PartyWorld::draw_players_last is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn draw_player_overlays(&mut self) {
            unreachable!(concat!(
                "PartyWorld::draw_player_overlays is not called by ",
                $who
            ))
        }
    };
}

/// The `PlayerWorld` methods that no earlier macro of the player's stubs covers (4c K0-D: new methods of the split traits).
#[allow(unused_macros)]
macro_rules! k0d_player_world_stubs {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn is_noticeable(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::is_noticeable is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn take_talk_button(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::take_talk_button is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn advance_by_velocity(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            velocity: &bt_core::math::vec3::Vec3,
        ) {
            unreachable!(concat!(
                "PlayerWorld::advance_by_velocity is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn state_lacks_trait_20000(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::state_lacks_trait_20000 is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn can_use_current(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::can_use_current is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn push_out_of_box(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            min: &bt_core::math::vec3::Vec3,
            max: &bt_core::math::vec3::Vec3,
        ) -> bool {
            unreachable!(concat!(
                "PlayerWorld::push_out_of_box is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn push_out_of_centred_box(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            centre: &bt_core::math::vec3::Vec3,
            half_x: f32,
            half_y: f32,
            half_z: f32,
        ) -> bool {
            unreachable!(concat!(
                "PlayerWorld::push_out_of_centred_box is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn push_out_of_turned_box(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            position: &bt_core::math::vec3::Vec3,
            rotation: &bt_core::math::vec3::Vec3,
            min: &bt_core::math::vec3::Vec3,
            max: &bt_core::math::vec3::Vec3,
        ) -> bool {
            unreachable!(concat!(
                "PlayerWorld::push_out_of_turned_box is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn first_person_view(&mut self, player: crate::actors::player::PlayerSlot) -> i32 {
            unreachable!(concat!(
                "PlayerWorld::first_person_view is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn transformation_mask_of(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> crate::actors::player::TransformationMask {
            unreachable!(concat!(
                "PlayerWorld::transformation_mask_of is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn state_timer_of(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            timer: crate::actors::player::PlayerStateTimerId,
        ) -> f32 {
            unreachable!(concat!(
                "PlayerWorld::state_timer_of is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn held_kind(&mut self, player: crate::actors::player::PlayerSlot) -> u32 {
            unreachable!(concat!("PlayerWorld::held_kind is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn floor_contact(&mut self, player: crate::actors::player::PlayerSlot) -> i32 {
            unreachable!(concat!(
                "PlayerWorld::floor_contact is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn whole_position_of(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            out: &mut [i32; 3],
        ) {
            unreachable!(concat!(
                "PlayerWorld::whole_position_of is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn extent_bounds_of(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> (f32, f32, f32) {
            unreachable!(concat!(
                "PlayerWorld::extent_bounds_of is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn snowball_size_of(&mut self, player: crate::actors::player::PlayerSlot) -> f32 {
            unreachable!(concat!(
                "PlayerWorld::snowball_size_of is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn ideal_rotation_of(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> bt_core::math::vec3::Vec3 {
            unreachable!(concat!(
                "PlayerWorld::ideal_rotation_of is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn surface_height_of(&mut self, player: crate::actors::player::PlayerSlot) -> f32 {
            unreachable!(concat!(
                "PlayerWorld::surface_height_of is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn lock_jump_button(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "PlayerWorld::lock_jump_button is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn in_state_traits_400000(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::in_state_traits_400000 is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn stands_still(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!("PlayerWorld::stands_still is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn in_class_a(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!("PlayerWorld::in_class_a is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn is_coughing(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!("PlayerWorld::is_coughing is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn in_state_6f(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!("PlayerWorld::in_state_6f is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn in_first_person_family(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::in_first_person_family is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn in_state_traits_200(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::in_state_traits_200 is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn has_flag_17(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!("PlayerWorld::has_flag_17 is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn high_above_water(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::high_above_water is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn stable_on_water_floor(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::stable_on_water_floor is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn swimming_at_surface(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::swimming_at_surface is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn in_climb_state(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::in_climb_state is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn looks_in_first_person(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::looks_in_first_person is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn strong_snowball(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::strong_snowball is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn has_hook(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!("PlayerWorld::has_hook is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn in_class_2(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!("PlayerWorld::in_class_2 is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn is_busy(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!("PlayerWorld::is_busy is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn locked_and_shrugging(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::locked_and_shrugging is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn in_class_12(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!("PlayerWorld::in_class_12 is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn clockwork_fits_at(&mut self, position: &bt_core::math::vec3::Vec3) -> bool {
            unreachable!(concat!(
                "PlayerWorld::clockwork_fits_at is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn in_state_traits_100000(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::in_state_traits_100000 is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn in_class_13(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!("PlayerWorld::in_class_13 is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn drone_mode_is_9(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::drone_mode_is_9 is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn resting_for_sub_game(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::resting_for_sub_game is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn in_class_8(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!("PlayerWorld::in_class_8 is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn shoes_worn(&mut self, player: crate::actors::player::PlayerSlot) -> i32 {
            unreachable!(concat!("PlayerWorld::shoes_worn is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn in_class_e(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!("PlayerWorld::in_class_e is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn not_fully_invulnerable(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::not_fully_invulnerable is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn has_egg_kind_7(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::has_egg_kind_7 is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn drone_mode_is_e(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::drone_mode_is_e is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn offers_item_at_height(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            position: &bt_core::math::vec3::Vec3,
            radius: f32,
            tolerance: f32,
            item: i32,
            receiver: crate::actors::framework::markers::MarkerId,
        ) -> bool {
            unreachable!(concat!(
                "PlayerWorld::offers_item_at_height is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn on_floor_or_flag_26(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::on_floor_or_flag_26 is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn clear_model_word_84(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "PlayerWorld::clear_model_word_84 is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn learn_ability(&mut self, ability: crate::actors::player::AbilityId) {
            unreachable!(concat!(
                "PlayerWorld::learn_ability is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn become_transformation(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            transformation: crate::actors::player::TransformationId,
        ) {
            unreachable!(concat!(
                "PlayerWorld::become_transformation is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn enter_spline_camera(&mut self, player: crate::actors::player::PlayerSlot, enter: i32) {
            unreachable!(concat!(
                "PlayerWorld::enter_spline_camera is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_egg_block(&mut self, player: crate::actors::player::PlayerSlot, allowed: i32) {
            unreachable!(concat!(
                "PlayerWorld::set_egg_block is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_ideal_rotation(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            rotation: &bt_core::math::vec3::Vec3,
        ) {
            unreachable!(concat!(
                "PlayerWorld::set_ideal_rotation is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_player_change_health(&mut self, delta: i32) {
            unreachable!(concat!(
                "PlayerWorld::main_player_change_health is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_player_lose_health(&mut self) {
            unreachable!(concat!(
                "PlayerWorld::main_player_lose_health is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_player_gain_health(&mut self) {
            unreachable!(concat!(
                "PlayerWorld::main_player_gain_health is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn show_health_display(&mut self, show: i32) {
            unreachable!(concat!(
                "PlayerWorld::show_health_display is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_player_health(&mut self) -> i32 {
            unreachable!(concat!(
                "PlayerWorld::main_player_health is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_player_max_health(&mut self) -> i32 {
            unreachable!(concat!(
                "PlayerWorld::main_player_max_health is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_main_player_health(&mut self, value: i32) {
            unreachable!(concat!(
                "PlayerWorld::set_main_player_health is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_player_locked(&mut self) -> bool {
            unreachable!(concat!(
                "PlayerWorld::main_player_locked is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn drone_walk_sequence(
            &mut self,
            target: &bt_core::math::vec3::Vec3,
            pace: crate::actors::player::state_machine::WalkPace,
            hook: Option<crate::actors::player::state_machine::drone::ArrivalHook<Self>>,
            argument: i32,
        ) {
            unreachable!(concat!(
                "PlayerWorld::drone_walk_sequence is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_player_throw_default(&mut self, point: &bt_core::math::vec3::Vec3) -> bool {
            unreachable!(concat!(
                "PlayerWorld::main_player_throw_default is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn state_has_interrupt_hook(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::state_has_interrupt_hook is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_input_frozen_of(&mut self, player: crate::actors::player::PlayerSlot, frozen: bool) {
            unreachable!(concat!(
                "PlayerWorld::set_input_frozen_of is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_drone_byte_04(&mut self, player: crate::actors::player::PlayerSlot, value: u8) {
            unreachable!(concat!(
                "PlayerWorld::set_drone_byte_04 is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_drone_byte_05(&mut self, player: crate::actors::player::PlayerSlot, value: u8) {
            unreachable!(concat!(
                "PlayerWorld::set_drone_byte_05 is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_drone_on_arrival(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            hook: Option<crate::actors::player::state_machine::drone::ArrivalHook<Self>>,
            argument: i32,
        ) {
            unreachable!(concat!(
                "PlayerWorld::set_drone_on_arrival is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn animation_of(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> crate::actors::player::appearance::animation::AnimControllerRef {
            unreachable!(concat!("PlayerWorld::animation_of is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn model_scale_of(&mut self, player: crate::actors::player::PlayerSlot) -> f32 {
            unreachable!(concat!(
                "PlayerWorld::model_scale_of is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn bounds_points_of(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> (bt_core::math::vec3::Vec3, bt_core::math::vec3::Vec3) {
            unreachable!(concat!(
                "PlayerWorld::bounds_points_of is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn common_vector_of(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> bt_core::math::vec3::Vec3 {
            unreachable!(concat!(
                "PlayerWorld::common_vector_of is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn common_byte_3c_of(&mut self, player: crate::actors::player::PlayerSlot) -> u8 {
            unreachable!(concat!(
                "PlayerWorld::common_byte_3c_of is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn in_first_person_class_of(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerWorld::in_first_person_class_of is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn item_word(&mut self, player: crate::actors::player::PlayerSlot, item: i32) -> i32 {
            unreachable!(concat!("PlayerWorld::item_word is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn show_item(&mut self, player: crate::actors::player::PlayerSlot, item: i32) {
            unreachable!(concat!("PlayerWorld::show_item is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn item_count(&mut self, player: crate::actors::player::PlayerSlot, item: i32) -> i32 {
            unreachable!(concat!("PlayerWorld::item_count is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn offer_climb(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            bottom: &bt_core::math::vec3::Vec3,
            top: &bt_core::math::vec3::Vec3,
            radius: f32,
            first: i32,
            second: i32,
        ) {
            unreachable!(concat!("PlayerWorld::offer_climb is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn offer_climb_at(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            bottom: &bt_core::math::vec3::Vec3,
            top: &bt_core::math::vec3::Vec3,
            radius: f32,
            first: i32,
            second: i32,
        ) {
            unreachable!(concat!(
                "PlayerWorld::offer_climb_at is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_model_banjo_alone(&mut self, player: crate::actors::player::PlayerSlot, value: u8) {
            unreachable!(concat!(
                "PlayerWorld::set_model_banjo_alone is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_model_shown_in_own_view(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            value: u8,
        ) {
            unreachable!(concat!(
                "PlayerWorld::set_model_shown_in_own_view is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_fixed_angles_of(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            value: &bt_core::math::vec3::Vec3,
        ) {
            unreachable!(concat!(
                "PlayerWorld::set_fixed_angles_of is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_carry_offsets(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            height: f32,
            second: f32,
        ) {
            unreachable!(concat!(
                "PlayerWorld::set_carry_offsets is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn move_to_prop(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!("PlayerWorld::move_to_prop is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn main_player_reset_drone_walk(&mut self) {
            unreachable!(concat!(
                "PlayerWorld::main_player_reset_drone_walk is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_player_set_drone_byte_04(&mut self, value: u8) {
            unreachable!(concat!(
                "PlayerWorld::main_player_set_drone_byte_04 is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_player_set_drone_on_arrival(
            &mut self,
            hook: Option<crate::actors::player::state_machine::drone::ArrivalHook<Self>>,
            argument: i32,
        ) {
            unreachable!(concat!(
                "PlayerWorld::main_player_set_drone_on_arrival is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_player_set_drone_byte_05(&mut self, value: u8) {
            unreachable!(concat!(
                "PlayerWorld::main_player_set_drone_byte_05 is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_player_retarget_walk(&mut self, target: &bt_core::math::vec3::Vec3) {
            unreachable!(concat!(
                "PlayerWorld::main_player_retarget_walk is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_player_walk_to(
            &mut self,
            target: &bt_core::math::vec3::Vec3,
            pace: crate::actors::player::state_machine::WalkPace,
        ) {
            unreachable!(concat!(
                "PlayerWorld::main_player_walk_to is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_player_can_talk(
            &mut self,
            transformations: crate::actors::player::TransformationMask,
            classes: u32,
        ) -> bool {
            unreachable!(concat!(
                "PlayerWorld::main_player_can_talk is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_player_can_talk_on_button(
            &mut self,
            transformations: crate::actors::player::TransformationMask,
            classes: u32,
        ) -> bool {
            unreachable!(concat!(
                "PlayerWorld::main_player_can_talk_on_button is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_player_push_out_of_box(
            &mut self,
            min: &bt_core::math::vec3::Vec3,
            max: &bt_core::math::vec3::Vec3,
        ) -> bool {
            unreachable!(concat!(
                "PlayerWorld::main_player_push_out_of_box is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_player_push_out_of_centred_box(
            &mut self,
            centre: &bt_core::math::vec3::Vec3,
            half_x: f32,
            half_y: f32,
            half_z: f32,
        ) -> bool {
            unreachable!(concat!(
                "PlayerWorld::main_player_push_out_of_centred_box is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_player_push_out_of_cylinder(
            &mut self,
            centre: &bt_core::math::vec3::Vec3,
            top: f32,
            bottom: f32,
            radius: f32,
        ) -> bool {
            unreachable!(concat!(
                "PlayerWorld::main_player_push_out_of_cylinder is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_player_rest_and_lock(&mut self, lock: crate::actors::player::ControlLock) {
            unreachable!(concat!(
                "PlayerWorld::main_player_rest_and_lock is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_player_attack_on(
            &mut self,
            target: Option<crate::actors::framework::markers::MarkerId>,
        ) -> crate::actors::player::AttackKind {
            unreachable!(concat!(
                "PlayerWorld::main_player_attack_on is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_player_touch_attack(&mut self) -> crate::actors::player::AttackKind {
            unreachable!(concat!(
                "PlayerWorld::main_player_touch_attack is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_player_animation(
            &mut self,
        ) -> crate::actors::player::appearance::animation::AnimControllerRef {
            unreachable!(concat!(
                "PlayerWorld::main_player_animation is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_player_transformation_mask(&mut self) -> crate::actors::player::TransformationMask {
            unreachable!(concat!(
                "PlayerWorld::main_player_transformation_mask is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_player_floor_flags(&mut self) -> u32 {
            unreachable!(concat!(
                "PlayerWorld::main_player_floor_flags is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_player_pitch(&mut self) -> f32 {
            unreachable!(concat!(
                "PlayerWorld::main_player_pitch is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_player_control_lock(&mut self) -> crate::actors::player::ControlLock {
            unreachable!(concat!(
                "PlayerWorld::main_player_control_lock is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_player_rotation(&mut self) -> bt_core::math::vec3::Vec3 {
            unreachable!(concat!(
                "PlayerWorld::main_player_rotation is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_player_medium_class(&mut self) -> crate::actors::player::MediumClass {
            unreachable!(concat!(
                "PlayerWorld::main_player_medium_class is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_player_velocity(&mut self) -> bt_core::math::vec3::Vec3 {
            unreachable!(concat!(
                "PlayerWorld::main_player_velocity is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_player_yaw(&mut self) -> f32 {
            unreachable!(concat!(
                "PlayerWorld::main_player_yaw is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_player_take_talk_button(&mut self) -> bool {
            unreachable!(concat!(
                "PlayerWorld::main_player_take_talk_button is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_player_use_held_item(&mut self, item: i32) {
            unreachable!(concat!(
                "PlayerWorld::main_player_use_held_item is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_player_has_transformation_in(
            &mut self,
            transformations: crate::actors::player::TransformationMask,
        ) -> bool {
            unreachable!(concat!(
                "PlayerWorld::main_player_has_transformation_in is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_player_faces_away_from(
            &mut self,
            target: &bt_core::math::vec3::Vec3,
            tolerance: f32,
        ) -> bool {
            unreachable!(concat!(
                "PlayerWorld::main_player_faces_away_from is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_player_stable(&mut self) -> bool {
            unreachable!(concat!(
                "PlayerWorld::main_player_stable is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_player_busy(&mut self) -> bool {
            unreachable!(concat!(
                "PlayerWorld::main_player_busy is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_player_learn_ability(&mut self, ability: crate::actors::player::AbilityId) {
            unreachable!(concat!(
                "PlayerWorld::main_player_learn_ability is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_player_hit(
            &mut self,
            kind: i32,
            from: crate::actors::player::state_machine::HitSource<'_>,
        ) -> bool {
            unreachable!(concat!(
                "PlayerWorld::main_player_hit is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_player_send_interrupt(
            &mut self,
            interrupt: crate::actors::player::InterruptId,
        ) -> crate::actors::player::InterruptReply {
            unreachable!(concat!(
                "PlayerWorld::main_player_send_interrupt is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_player_send_interrupt_from(
            &mut self,
            interrupt: crate::actors::player::InterruptId,
            marker: Option<crate::actors::framework::markers::MarkerId>,
        ) -> crate::actors::player::InterruptReply {
            unreachable!(concat!(
                "PlayerWorld::main_player_send_interrupt_from is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_player_send_interrupt_with_word(
            &mut self,
            interrupt: crate::actors::player::InterruptId,
            word: i32,
        ) -> crate::actors::player::InterruptReply {
            unreachable!(concat!(
                "PlayerWorld::main_player_send_interrupt_with_word is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_player_send_interrupt_at(
            &mut self,
            interrupt: crate::actors::player::InterruptId,
            position: &bt_core::math::vec3::Vec3,
        ) -> crate::actors::player::InterruptReply {
            unreachable!(concat!(
                "PlayerWorld::main_player_send_interrupt_at is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_player_set_held(&mut self, held: i32) {
            unreachable!(concat!(
                "PlayerWorld::main_player_set_held is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_player_place(&mut self, position: &bt_core::math::vec3::Vec3) {
            unreachable!(concat!(
                "PlayerWorld::main_player_place is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_player_set_rotation(&mut self, rotation: &bt_core::math::vec3::Vec3) {
            unreachable!(concat!(
                "PlayerWorld::main_player_set_rotation is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_player_set_control_lock_at(
            &mut self,
            lock: crate::actors::player::ControlLock,
            target: Option<&bt_core::math::vec3::Vec3>,
        ) {
            unreachable!(concat!(
                "PlayerWorld::main_player_set_control_lock_at is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_player_next_position(&mut self) -> bt_core::math::vec3::Vec3 {
            unreachable!(concat!(
                "PlayerWorld::main_player_next_position is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_player_move_to(&mut self, position: &bt_core::math::vec3::Vec3) {
            unreachable!(concat!(
                "PlayerWorld::main_player_move_to is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_player_transform(
            &mut self,
            transformation: crate::actors::player::TransformationId,
        ) -> bool {
            unreachable!(concat!(
                "PlayerWorld::main_player_transform is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_player_set_lock_target(&mut self, target: Option<&bt_core::math::vec3::Vec3>) {
            unreachable!(concat!(
                "PlayerWorld::main_player_set_lock_target is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn main_player_set_model_banjo_alone(&mut self, value: u8) {
            unreachable!(concat!(
                "PlayerWorld::main_player_set_model_banjo_alone is not called by ",
                $who
            ))
        }
    };
}

/// The `PlayerInputWorld` methods that no earlier macro of the player's stubs covers (4c K0-D: new methods of the split traits).
#[allow(unused_macros)]
macro_rules! k0d_player_input_world_stubs {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn button_held(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            button: bt_input::mapping::ControllerButton,
        ) -> bool {
            unreachable!(concat!(
                "PlayerInputWorld::button_held is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn button_pressed(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            button: bt_input::mapping::ControllerButton,
        ) -> bool {
            unreachable!(concat!(
                "PlayerInputWorld::button_pressed is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn controller_of(&mut self, player: crate::actors::player::PlayerSlot) -> i32 {
            unreachable!(concat!(
                "PlayerInputWorld::controller_of is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_controller(&mut self, player: crate::actors::player::PlayerSlot, controller: i32) {
            unreachable!(concat!(
                "PlayerInputWorld::set_controller is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn stick_angle_in_view(&mut self, player: crate::actors::player::PlayerSlot) -> f32 {
            unreachable!(concat!(
                "PlayerInputWorld::stick_angle_in_view is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn tapped_r(&mut self, player: crate::actors::player::PlayerSlot, frames: i32) -> bool {
            unreachable!(concat!(
                "PlayerInputWorld::tapped_r is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn move_ready(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            which: crate::actors::player::input::MoveCheck,
        ) -> bool {
            unreachable!(concat!(
                "PlayerInputWorld::move_ready is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn can_rejoin(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerInputWorld::can_rejoin is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn may_move(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerInputWorld::may_move is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn faces_away_from(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            target: &bt_core::math::vec3::Vec3,
            tolerance: f32,
        ) -> bool {
            unreachable!(concat!(
                "PlayerInputWorld::faces_away_from is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn aims_at(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            target: &bt_core::math::vec3::Vec3,
            tolerance: f32,
        ) -> bool {
            unreachable!(concat!("PlayerInputWorld::aims_at is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn rumble(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            request: crate::actors::player::input::RumbleRequest,
        ) {
            unreachable!(concat!("PlayerInputWorld::rumble is not called by ", $who))
        }
    };
}

/// The `VitalsWorld` methods that no earlier macro of the player's stubs covers (4c K0-D: new methods of the split traits).
#[allow(unused_macros)]
macro_rules! k0d_vitals_world_stubs {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn health(&mut self, player: crate::actors::player::PlayerSlot) -> i32 {
            unreachable!(concat!("VitalsWorld::health is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn max_health(&mut self, player: crate::actors::player::PlayerSlot) -> i32 {
            unreachable!(concat!("VitalsWorld::max_health is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn set_health(&mut self, player: crate::actors::player::PlayerSlot, value: i32) {
            unreachable!(concat!("VitalsWorld::set_health is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn pause_air(&mut self, paused: i32) {
            unreachable!(concat!("VitalsWorld::pause_air is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn reset_fall_height(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "VitalsWorld::reset_fall_height is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn enter_water(&mut self, water: i32) {
            unreachable!(concat!("VitalsWorld::enter_water is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn leave_water(&mut self) {
            unreachable!(concat!("VitalsWorld::leave_water is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn init_air(&mut self) {
            unreachable!(concat!("VitalsWorld::init_air is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn save_air(&mut self) {
            unreachable!(concat!("VitalsWorld::save_air is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn forget_air(&mut self) {
            unreachable!(concat!("VitalsWorld::forget_air is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn learn_air_upgrade(&mut self) {
            unreachable!(concat!(
                "VitalsWorld::learn_air_upgrade is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_damage_blocked(&mut self, blocked: i32) {
            unreachable!(concat!(
                "VitalsWorld::set_damage_blocked is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn init_deathmatch_health(&mut self, player: crate::actors::player::PlayerSlot, max: i32) {
            unreachable!(concat!(
                "VitalsWorld::init_deathmatch_health is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_shared_health(&mut self, shared: i32) {
            unreachable!(concat!(
                "VitalsWorld::set_shared_health is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn shared_health(&mut self) -> i32 {
            unreachable!(concat!(
                "VitalsWorld::shared_health is not called by ",
                $who
            ))
        }
    };
}

/// The methods of `VitalsWorld` that 4b declared (committed before K0-D); an impl of the trait that already exists has them.
#[allow(unused_macros)]
macro_rules! k0d_vitals_world_committed_stubs {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn update_air(&mut self) {
            unreachable!(concat!("VitalsWorld::update_air is not called by ", $who))
        }
    };
}

/// The `LifecycleWorld` methods that no earlier macro of the player's stubs covers (4c K0-D: new methods of the split traits).
#[allow(unused_macros)]
macro_rules! k0d_lifecycle_world_stubs {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn run_step(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            step: crate::actors::player::lifecycle::LifecycleStep,
        ) {
            unreachable!(concat!("LifecycleWorld::run_step is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn new_player(&mut self, slot: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "LifecycleWorld::new_player is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn free_player(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "LifecycleWorld::free_player is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn update_player(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "LifecycleWorld::update_player is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn draw_player(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            list: &mut bt_render::gfx::display_list::DisplayList,
        ) {
            unreachable!(concat!(
                "LifecycleWorld::draw_player is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn draw_overlays(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "LifecycleWorld::draw_overlays is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_active(&mut self, player: crate::actors::player::PlayerSlot, active: i32) {
            unreachable!(concat!(
                "LifecycleWorld::set_active is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn enter_map(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!("LifecycleWorld::enter_map is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn set_transformation(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            transformation: crate::actors::player::TransformationId,
        ) {
            unreachable!(concat!(
                "LifecycleWorld::set_transformation is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn hurt_sound(&mut self, player: crate::actors::player::PlayerSlot, sound: i32) -> bool {
            unreachable!(concat!(
                "LifecycleWorld::hurt_sound is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn is_dragon_kazooie(&mut self) -> bool {
            unreachable!(concat!(
                "LifecycleWorld::is_dragon_kazooie is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn defer_call(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            hook: fn(&mut Self, i32),
            argument: i32,
        ) where
            Self: Sized,
        {
            unreachable!(concat!(
                "LifecycleWorld::defer_call is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn reset_handover_for_game(&mut self) {
            unreachable!(concat!(
                "LifecycleWorld::reset_handover_for_game is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn reset_handover_for_session(&mut self) {
            unreachable!(concat!(
                "LifecycleWorld::reset_handover_for_session is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn clear_shoe_times(&mut self) {
            unreachable!(concat!(
                "LifecycleWorld::clear_shoe_times is not called by ",
                $who
            ))
        }
    };
}

/// The `StateMachineWorld` methods that no earlier macro of the player's stubs covers (4c K0-D: new methods of the split traits).
#[allow(unused_macros)]
macro_rules! k0d_state_machine_world_stubs {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn set_state(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            state: crate::actors::player::PlayerStateId,
        ) {
            unreachable!(concat!(
                "StateMachineWorld::set_state is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn send_interrupt_with_value(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            interrupt: crate::actors::player::InterruptId,
            value: f32,
        ) -> crate::actors::player::InterruptReply {
            unreachable!(concat!(
                "StateMachineWorld::send_interrupt_with_value is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn send_interrupt_at(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            interrupt: crate::actors::player::InterruptId,
            position: &bt_core::math::vec3::Vec3,
        ) -> crate::actors::player::InterruptReply {
            unreachable!(concat!(
                "StateMachineWorld::send_interrupt_at is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn send_interrupt_from(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            interrupt: crate::actors::player::InterruptId,
            marker: Option<crate::actors::framework::markers::MarkerId>,
        ) -> crate::actors::player::InterruptReply {
            unreachable!(concat!(
                "StateMachineWorld::send_interrupt_from is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn queue_interrupt(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            interrupt: crate::actors::player::InterruptId,
        ) {
            unreachable!(concat!(
                "StateMachineWorld::queue_interrupt is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn answer_interrupt(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "StateMachineWorld::answer_interrupt is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn answer_interrupt_carrying(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "StateMachineWorld::answer_interrupt_carrying is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn answer_interrupt_later(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "StateMachineWorld::answer_interrupt_later is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn rest_and_lock(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            lock: crate::actors::player::ControlLock,
        ) {
            unreachable!(concat!(
                "StateMachineWorld::rest_and_lock is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn give_item(&mut self, player: crate::actors::player::PlayerSlot, item: i32, amount: i32) {
            unreachable!(concat!(
                "StateMachineWorld::give_item is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn hit(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            kind: i32,
            from: crate::actors::player::state_machine::HitSource<'_>,
        ) -> bool {
            unreachable!(concat!("StateMachineWorld::hit is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn push(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            kind: i32,
            from: crate::actors::player::state_machine::HitSource<'_>,
        ) -> bool {
            unreachable!(concat!("StateMachineWorld::push is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn throw_from(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            point: &bt_core::math::vec3::Vec3,
            speed: f32,
            fall: f32,
            strong: bool,
        ) -> bool {
            unreachable!(concat!(
                "StateMachineWorld::throw_from is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn shoot(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            shooter: i32,
            kind: i32,
            damage: i32,
            from: &bt_core::math::vec3::Vec3,
        ) -> bool {
            unreachable!(concat!("StateMachineWorld::shoot is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn interrupt_48(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            marker: Option<crate::actors::framework::markers::MarkerId>,
            word: i32,
        ) -> bool {
            unreachable!(concat!(
                "StateMachineWorld::interrupt_48 is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn transform(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            transformation: crate::actors::player::TransformationId,
        ) -> bool {
            unreachable!(concat!(
                "StateMachineWorld::transform is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn held_item_ready_of(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "StateMachineWorld::held_item_ready_of is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn fall_state(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> crate::actors::player::PlayerStateId {
            unreachable!(concat!(
                "StateMachineWorld::fall_state is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn jump_state(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> crate::actors::player::PlayerStateId {
            unreachable!(concat!(
                "StateMachineWorld::jump_state is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn attack_state(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            state: crate::actors::player::PlayerStateId,
            in_air: bool,
        ) -> crate::actors::player::PlayerStateId {
            unreachable!(concat!(
                "StateMachineWorld::attack_state is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn state_from_buttons(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            state: crate::actors::player::PlayerStateId,
        ) -> crate::actors::player::PlayerStateId {
            unreachable!(concat!(
                "StateMachineWorld::state_from_buttons is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn state_from_flags(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            state: crate::actors::player::PlayerStateId,
        ) -> crate::actors::player::PlayerStateId {
            unreachable!(concat!(
                "StateMachineWorld::state_from_flags is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_modes(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            animation: crate::actors::player::PlayerAnimUpdateMode,
            yaw: crate::actors::player::YawUpdateMode,
            turn: crate::actors::player::TurnMode,
            physics: crate::actors::player::PlayerPhysicsMode,
        ) {
            unreachable!(concat!(
                "StateMachineWorld::set_modes is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn signal_death(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "StateMachineWorld::signal_death is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn walk_to(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            target: &bt_core::math::vec3::Vec3,
            pace: crate::actors::player::state_machine::WalkPace,
        ) {
            unreachable!(concat!(
                "StateMachineWorld::walk_to is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn retarget_walk(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            target: &bt_core::math::vec3::Vec3,
        ) {
            unreachable!(concat!(
                "StateMachineWorld::retarget_walk is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn drone_state(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            request: crate::actors::player::state_machine::DroneRequest<'_>,
        ) -> crate::actors::player::PlayerStateId {
            unreachable!(concat!(
                "StateMachineWorld::drone_state is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn death_state(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> crate::actors::player::PlayerStateId {
            unreachable!(concat!(
                "StateMachineWorld::death_state is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn hurt_state(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> crate::actors::player::PlayerStateId {
            unreachable!(concat!(
                "StateMachineWorld::hurt_state is not called by ",
                $who
            ))
        }
    };
}

/// The `MovementWorld` methods that no earlier macro of the player's stubs covers (4c K0-D: new methods of the split traits).
#[allow(unused_macros)]
macro_rules! k0d_movement_world_stubs {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn path_tangent(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> bt_core::math::vec3::Vec3 {
            unreachable!(concat!(
                "MovementWorld::path_tangent is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn leave_path(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!("MovementWorld::leave_path is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn enter_path_at(&mut self, player: crate::actors::player::PlayerSlot, progress: f32) {
            unreachable!(concat!(
                "MovementWorld::enter_path_at is not called by ",
                $who
            ))
        }
    };
}

/// The methods of `MovementWorld` that 4b declared (committed before K0-D); an impl of the trait that already exists has them.
#[allow(unused_macros)]
macro_rules! k0d_movement_world_committed_stubs {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn set_physics_mode(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            mode: crate::actors::player::PlayerPhysicsMode,
        ) {
            unreachable!(concat!(
                "MovementWorld::set_physics_mode is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn update_ground_tracker(
            &mut self,
            tracker: crate::actors::player::movement::GroundTrackerRef,
        ) {
            unreachable!(concat!(
                "MovementWorld::update_ground_tracker is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn tracker_floor_height(
            &mut self,
            tracker: crate::actors::player::movement::GroundTrackerRef,
        ) -> f32 {
            unreachable!(concat!(
                "MovementWorld::tracker_floor_height is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn tracker_floor_normal(
            &mut self,
            tracker: crate::actors::player::movement::GroundTrackerRef,
        ) -> bt_core::math::vec3::Vec3 {
            unreachable!(concat!(
                "MovementWorld::tracker_floor_normal is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn tracker_step_height(
            &mut self,
            tracker: crate::actors::player::movement::GroundTrackerRef,
        ) -> f32 {
            unreachable!(concat!(
                "MovementWorld::tracker_step_height is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_tracker_position(
            &mut self,
            tracker: crate::actors::player::movement::GroundTrackerRef,
            position: &bt_core::math::vec3::Vec3,
        ) {
            unreachable!(concat!(
                "MovementWorld::set_tracker_position is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_tracker_skip(
            &mut self,
            tracker: crate::actors::player::movement::GroundTrackerRef,
            skip: crate::world::spatial::SurfaceFlags,
        ) {
            unreachable!(concat!(
                "MovementWorld::set_tracker_skip is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn mover_state(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> crate::subsystems::collision::mover::MoverState<Self> {
            unreachable!(concat!(
                "MovementWorld::mover_state is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_mover_state(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            state: crate::subsystems::collision::mover::MoverState<Self>,
        ) {
            unreachable!(concat!(
                "MovementWorld::set_mover_state is not called by ",
                $who
            ))
        }
    };
}

/// The `PlayerCollisionWorld` methods that no earlier macro of the player's stubs covers (4c K0-D: new methods of the split traits).
#[allow(unused_macros)]
macro_rules! k0d_player_collision_world_stubs {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn marker_collidable(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerCollisionWorld::marker_collidable is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn water_triangle_of(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> crate::world::spatial::CollisionTriangle {
            unreachable!(concat!(
                "PlayerCollisionWorld::water_triangle_of is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn surface_kind(&mut self, player: crate::actors::player::PlayerSlot) -> i32 {
            unreachable!(concat!(
                "PlayerCollisionWorld::surface_kind is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn hit_sphere_position(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            sphere: usize,
        ) -> bt_core::math::vec3::Vec3 {
            unreachable!(concat!(
                "PlayerCollisionWorld::hit_sphere_position is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn can_grab_ledge(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerCollisionWorld::can_grab_ledge is not called by ",
                $who
            ))
        }
    };
}

/// The `AppearanceWorld` methods that no earlier macro of the player's stubs covers (4c K0-D: new methods of the split traits).
#[allow(unused_macros)]
macro_rules! k0d_appearance_world_stubs {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn model_mid_point(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> bt_core::math::vec3::Vec3 {
            unreachable!(concat!(
                "AppearanceWorld::model_mid_point is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn bone_position(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            bone: i32,
        ) -> bt_core::math::vec3::Vec3 {
            unreachable!(concat!(
                "AppearanceWorld::bone_position is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn model_alpha(&mut self, player: crate::actors::player::PlayerSlot) -> i32 {
            unreachable!(concat!(
                "AppearanceWorld::model_alpha is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn reload_model(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "AppearanceWorld::reload_model is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn draw_model(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            list: &mut bt_render::gfx::display_list::DisplayList,
        ) {
            unreachable!(concat!(
                "AppearanceWorld::draw_model is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_expression(&mut self, player: crate::actors::player::PlayerSlot, expression: i32) {
            unreachable!(concat!(
                "AppearanceWorld::set_expression is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_backpack_pose(&mut self, player: crate::actors::player::PlayerSlot, mode: u32) {
            unreachable!(concat!(
                "AppearanceWorld::set_backpack_pose is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn make_invisible(&mut self, player: crate::actors::player::PlayerSlot, time: f32) {
            unreachable!(concat!(
                "AppearanceWorld::make_invisible is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn squash(&mut self, player: crate::actors::player::PlayerSlot, kind: i32) {
            unreachable!(concat!("AppearanceWorld::squash is not called by ", $who))
        }
    };
}

/// The `PlayerEffectsWorld` methods that no earlier macro of the player's stubs covers (4c K0-D: new methods of the split traits).
#[allow(unused_macros)]
macro_rules! k0d_player_effects_world_stubs {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn play_sound_plain(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            sound: i32,
            pitch: f32,
        ) {
            unreachable!(concat!(
                "PlayerEffectsWorld::play_sound_plain is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn play_voice(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            sound: i32,
            pitch: f32,
        ) {
            unreachable!(concat!(
                "PlayerEffectsWorld::play_voice is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn play_step_sound(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            second_list: bool,
        ) {
            unreachable!(concat!(
                "PlayerEffectsWorld::play_step_sound is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn start_source(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            source: Option<bt_audio::sfx::SourceId>,
            script: crate::actors::framework::world::SoundScriptRef,
        ) -> bt_audio::sfx::SourceId {
            unreachable!(concat!(
                "PlayerEffectsWorld::start_source is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn refresh_footsteps(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "PlayerEffectsWorld::refresh_footsteps is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn alarm_beep(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            previous: f32,
            time: f32,
        ) {
            unreachable!(concat!(
                "PlayerEffectsWorld::alarm_beep is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_cough(&mut self, player: crate::actors::player::PlayerSlot, state: i32) {
            unreachable!(concat!(
                "PlayerEffectsWorld::set_cough is not called by ",
                $who
            ))
        }
    };
}

/// The `AbilitiesWorld` methods that no earlier macro of the player's stubs covers (4c K0-D: new methods of the split traits).
#[allow(unused_macros)]
macro_rules! k0d_abilities_world_stubs {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn touch_attack(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> crate::actors::player::AttackKind {
            unreachable!(concat!(
                "AbilitiesWorld::touch_attack is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn walk_to_actor(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            point: &bt_core::math::vec3::Vec3,
            actor: crate::actors::framework::markers::MarkerId,
        ) {
            unreachable!(concat!(
                "AbilitiesWorld::walk_to_actor is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn hand_item(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            item: i32,
            receiver: crate::actors::framework::markers::MarkerId,
        ) -> bool {
            unreachable!(concat!("AbilitiesWorld::hand_item is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn hold_item(&mut self, player: crate::actors::player::PlayerSlot, item: i32) {
            unreachable!(concat!("AbilitiesWorld::hold_item is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn use_held_item(&mut self, player: crate::actors::player::PlayerSlot, item: i32) {
            unreachable!(concat!(
                "AbilitiesWorld::use_held_item is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn release_held(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "AbilitiesWorld::release_held is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn select_egg(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            wanted: crate::actors::player::EggKind,
        ) {
            unreachable!(concat!(
                "AbilitiesWorld::select_egg is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_unlimited_eggs(&mut self, player: crate::actors::player::PlayerSlot, time: f32) {
            unreachable!(concat!(
                "AbilitiesWorld::set_unlimited_eggs is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_shoes(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            mode: crate::actors::player::ShoesMode,
        ) {
            unreachable!(concat!("AbilitiesWorld::set_shoes is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn set_first_person(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            mode: crate::actors::player::FirstPersonMode,
        ) {
            unreachable!(concat!(
                "AbilitiesWorld::set_first_person is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn allow_first_person(&mut self, player: crate::actors::player::PlayerSlot, allowed: i32) {
            unreachable!(concat!(
                "AbilitiesWorld::allow_first_person is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn shot_ray(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> (bt_core::math::vec3::Vec3, bt_core::math::vec3::Vec3) {
            unreachable!(concat!("AbilitiesWorld::shot_ray is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn change_ammo(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            egg: crate::actors::player::EggKind,
            delta: i32,
        ) -> i16 {
            unreachable!(concat!(
                "AbilitiesWorld::change_ammo is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn spend_item(
            &mut self,
            state: &mut i32,
            failure: i32,
            success: i32,
            item: i32,
            amount: i32,
        ) {
            unreachable!(concat!(
                "AbilitiesWorld::spend_item is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn egg_impact(
            &mut self,
            egg: crate::actors::framework::markers::MarkerId,
        ) -> (
            bt_core::math::vec3::Vec3,
            crate::actors::player::EggKind,
            i16,
        ) {
            unreachable!(concat!(
                "AbilitiesWorld::egg_impact is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn egg_hit_kind(&mut self, egg: crate::actors::player::EggKind) -> u8 {
            unreachable!(concat!(
                "AbilitiesWorld::egg_hit_kind is not called by ",
                $who
            ))
        }
    };
}

/// The `PlayerStatesWorld` methods that no earlier macro of the player's stubs covers (4c K0-D: new methods of the split traits).
#[allow(unused_macros)]
macro_rules! k0d_player_states_world_stubs {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn drone_enter(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "PlayerStatesWorld::drone_enter is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn drone_update(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "PlayerStatesWorld::drone_update is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn drone_exit(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "PlayerStatesWorld::drone_exit is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn drone_interrupt(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "PlayerStatesWorld::drone_interrupt is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn clamp_look_pitch(&mut self, pitch: f32) -> f32 {
            unreachable!(concat!(
                "PlayerStatesWorld::clamp_look_pitch is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn state_after_rest(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> crate::actors::player::PlayerStateId {
            unreachable!(concat!(
                "PlayerStatesWorld::state_after_rest is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn leave_rest(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "PlayerStatesWorld::leave_rest is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn enter_rest(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "PlayerStatesWorld::enter_rest is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn enter_rest_pose(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "PlayerStatesWorld::enter_rest_pose is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn update_rest(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
            unreachable!(concat!(
                "PlayerStatesWorld::update_rest is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn trigger_death(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "PlayerStatesWorld::trigger_death is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn announce_death(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "PlayerStatesWorld::announce_death is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn start_death(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            speed: f32,
            vertical_velocity: f32,
            gravity: f32,
        ) {
            unreachable!(concat!(
                "PlayerStatesWorld::start_death is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn start_death_with_camera(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            speed: f32,
            vertical_velocity: f32,
            gravity: f32,
            camera_height: f32,
        ) {
            unreachable!(concat!(
                "PlayerStatesWorld::start_death_with_camera is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn update_death(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "PlayerStatesWorld::update_death is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn leave_death(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "PlayerStatesWorld::leave_death is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn start_death_in_place(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            camera_height: f32,
        ) {
            unreachable!(concat!(
                "PlayerStatesWorld::start_death_in_place is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn update_death_in_place(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "PlayerStatesWorld::update_death_in_place is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn leave_death_in_place(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "PlayerStatesWorld::leave_death_in_place is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn answer_death_interrupt(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "PlayerStatesWorld::answer_death_interrupt is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn set_death_terminal_velocity(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "PlayerStatesWorld::set_death_terminal_velocity is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn land_hard(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "PlayerStatesWorld::land_hard is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn crouch_next_state(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            next: crate::actors::player::PlayerStateId,
        ) -> crate::actors::player::PlayerStateId {
            unreachable!(concat!(
                "PlayerStatesWorld::crouch_next_state is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn stand_next_state(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            next: crate::actors::player::PlayerStateId,
        ) -> crate::actors::player::PlayerStateId {
            unreachable!(concat!(
                "PlayerStatesWorld::stand_next_state is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn apply_walk_speed(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "PlayerStatesWorld::apply_walk_speed is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn walk_max_speed(&mut self, player: crate::actors::player::PlayerSlot) -> f32 {
            unreachable!(concat!(
                "PlayerStatesWorld::walk_max_speed is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn jump_scratch_word(&mut self, player: crate::actors::player::PlayerSlot) -> i32 {
            unreachable!(concat!(
                "PlayerStatesWorld::jump_scratch_word is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn enter_kazooie_state(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "PlayerStatesWorld::enter_kazooie_state is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn leave_kazooie_state(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "PlayerStatesWorld::leave_kazooie_state is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn apply_kazooie_walk_speed(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "PlayerStatesWorld::apply_kazooie_walk_speed is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn kazooie_jump_state(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> crate::actors::player::PlayerStateId {
            unreachable!(concat!(
                "PlayerStatesWorld::kazooie_jump_state is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn kazooie_stand_next_state(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            next: crate::actors::player::PlayerStateId,
        ) -> crate::actors::player::PlayerStateId {
            unreachable!(concat!(
                "PlayerStatesWorld::kazooie_stand_next_state is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn answer_first_person_interrupt(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "PlayerStatesWorld::answer_first_person_interrupt is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn link_clockwork(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            other: crate::actors::player::PlayerSlot,
        ) {
            unreachable!(concat!(
                "PlayerStatesWorld::link_clockwork is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn first_person_profile_values(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> (f32, f32, f32) {
            unreachable!(concat!(
                "PlayerStatesWorld::first_person_profile_values is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn first_person_aim_values(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> (f32, f32) {
            unreachable!(concat!(
                "PlayerStatesWorld::first_person_aim_values is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn apply_first_person_camera(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "PlayerStatesWorld::apply_first_person_camera is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn touch_other_players(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "PlayerStatesWorld::touch_other_players is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn update_first_person_movement(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "PlayerStatesWorld::update_first_person_movement is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn pace_first_person_animation(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            speed: f32,
        ) {
            unreachable!(concat!(
                "PlayerStatesWorld::pace_first_person_animation is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn first_person_view_model_placement(
            &mut self,
            player: crate::actors::player::PlayerSlot,
        ) -> (bt_core::math::vec3::Vec3, bt_core::math::vec3::Vec3) {
            unreachable!(concat!(
                "PlayerStatesWorld::first_person_view_model_placement is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn evaluate_first_person_animation(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            which: i32,
        ) {
            unreachable!(concat!(
                "PlayerStatesWorld::evaluate_first_person_animation is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn draw_first_person_overlay(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "PlayerStatesWorld::draw_first_person_overlay is not called by ",
                $who
            ))
        }
    };
}

/// The `ParticleWorld` methods that wave 4b's step `rest_effects` added (D-4b-5).
#[allow(unused_macros)]
macro_rules! k0d_particle_world_stubs {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn draw_emitters_second_pass(
            &mut self,
            list: &mut bt_render::gfx::display_list::DisplayList,
        ) {
            unreachable!(concat!(
                "ParticleWorld::draw_emitters_second_pass is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn draw_emitters_first_pass(
            &mut self,
            list: &mut bt_render::gfx::display_list::DisplayList,
        ) {
            unreachable!(concat!(
                "ParticleWorld::draw_emitters_first_pass is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn draw_weather(&mut self) {
            unreachable!(concat!(
                "ParticleWorld::draw_weather is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn add_emitter(&mut self, capacity: i32) -> bt_render::particles::manager::EmitterId {
            unreachable!(concat!(
                "ParticleWorld::add_emitter is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn debris_emitter(&mut self, kind: u8) -> bt_render::particles::manager::EmitterId {
            unreachable!(concat!(
                "ParticleWorld::debris_emitter is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn create_from_script(
            &mut self,
            position: &bt_core::math::vec3::Vec3,
            point: Option<&bt_core::math::vec3::Vec3>,
            scale: f32,
            count: i32,
            script: crate::actors::framework::world::ParticleScriptRef,
        ) -> bt_render::particles::manager::EmitterId {
            unreachable!(concat!(
                "ParticleWorld::create_from_script is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn spawn_particles(
            &mut self,
            emitter: bt_render::particles::manager::EmitterId,
            count: i32,
        ) {
            unreachable!(concat!(
                "ParticleWorld::spawn_particles is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn configure_emitter(
            &mut self,
            emitter: bt_render::particles::manager::EmitterId,
            setting: crate::actors::framework::world::EmitterSetting,
        ) {
            unreachable!(concat!(
                "ParticleWorld::configure_emitter is not called by ",
                $who
            ))
        }
    };
}

/// The `EffectsWorld` methods of wave 4d's step 4d-0 (INTERFACE 5.2.1): every one is unreached in a test world.
#[allow(unused_macros)]
macro_rules! k0d_effects_world_stubs {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn fade_out_light(
            &mut self,
            light: bt_render::lighting::light_list::LightId,
            duration: f32,
            flags: i32,
        ) -> i32 {
            unreachable!(concat!(
                "EffectsWorld::fade_out_light is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn spawn_spell_bag_effect(&mut self) {
            unreachable!(concat!(
                "EffectsWorld::spawn_spell_bag_effect is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn spawn_smoke_puff(
            &mut self,
            position: &bt_core::math::vec3::Vec3,
        ) -> bt_render::particles::manager::EmitterId {
            unreachable!(concat!(
                "EffectsWorld::spawn_smoke_puff is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn spawn_sparkle(&mut self, position: &bt_core::math::vec3::Vec3, kind: i32) {
            unreachable!(concat!(
                "EffectsWorld::spawn_sparkle is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn spawn_twinkle(&mut self, position: &bt_core::math::vec3::Vec3, sprite: i32) {
            unreachable!(concat!(
                "EffectsWorld::spawn_twinkle is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn spawn_air_bubbles(
            &mut self,
            position: &bt_core::math::vec3::Vec3,
            half_size: f32,
            count: f32,
            scale: f32,
        ) -> bt_render::particles::manager::EmitterId {
            unreachable!(concat!(
                "EffectsWorld::spawn_air_bubbles is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn spawn_ripple(&mut self, size: i32, position: &bt_core::math::vec3::Vec3) {
            unreachable!(concat!(
                "EffectsWorld::spawn_ripple is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn spawn_splash(
            &mut self,
            position: &bt_core::math::vec3::Vec3,
            size: f32,
        ) -> bt_render::particles::manager::EmitterId {
            unreachable!(concat!(
                "EffectsWorld::spawn_splash is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn spawn_flat_splash(&mut self, position: &bt_core::math::vec3::Vec3) {
            unreachable!(concat!(
                "EffectsWorld::spawn_flat_splash is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn spawn_egg_burst(&mut self, kind: i32, position: &bt_core::math::vec3::Vec3, value: f32) {
            unreachable!(concat!(
                "EffectsWorld::spawn_egg_burst is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn spawn_egg_effect_1(
            &mut self,
            position: &bt_core::math::vec3::Vec3,
            value: f32,
        ) -> bt_render::particles::manager::EmitterId {
            unreachable!(concat!(
                "EffectsWorld::spawn_egg_effect_1 is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn spawn_egg_effect_2(
            &mut self,
            position: &bt_core::math::vec3::Vec3,
            value: f32,
        ) -> bt_render::particles::manager::EmitterId {
            unreachable!(concat!(
                "EffectsWorld::spawn_egg_effect_2 is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn spawn_egg_effect_3(
            &mut self,
            position: &bt_core::math::vec3::Vec3,
            value: f32,
        ) -> bt_render::particles::manager::EmitterId {
            unreachable!(concat!(
                "EffectsWorld::spawn_egg_effect_3 is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn spawn_egg_effect_4(
            &mut self,
            position: &bt_core::math::vec3::Vec3,
            value: f32,
        ) -> bt_render::particles::manager::EmitterId {
            unreachable!(concat!(
                "EffectsWorld::spawn_egg_effect_4 is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn spawn_egg_effect_5(
            &mut self,
            position: &bt_core::math::vec3::Vec3,
            velocity: Option<&bt_core::math::vec3::Vec3>,
            value: f32,
        ) -> bt_render::particles::manager::EmitterId {
            unreachable!(concat!(
                "EffectsWorld::spawn_egg_effect_5 is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn spawn_egg_effect_6(
            &mut self,
            position: &bt_core::math::vec3::Vec3,
            value: f32,
            velocity: &bt_core::math::vec3::Vec3,
        ) -> bt_render::particles::manager::EmitterId {
            unreachable!(concat!(
                "EffectsWorld::spawn_egg_effect_6 is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn spawn_egg_effect_7(
            &mut self,
            position: &bt_core::math::vec3::Vec3,
            velocity: &bt_core::math::vec3::Vec3,
            value: f32,
        ) {
            unreachable!(concat!(
                "EffectsWorld::spawn_egg_effect_7 is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn spawn_egg_effect_8(
            &mut self,
            position: &bt_core::math::vec3::Vec3,
            velocity: &bt_core::math::vec3::Vec3,
            value: f32,
        ) {
            unreachable!(concat!(
                "EffectsWorld::spawn_egg_effect_8 is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn new_step_sounds(
            &mut self,
        ) -> Box<crate::subsystems::effects::footsteps::StepSounds<Self>> {
            unreachable!(concat!(
                "EffectsWorld::new_step_sounds is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn free_step_sounds(
            &mut self,
            sounds: Box<crate::subsystems::effects::footsteps::StepSounds<Self>>,
        ) {
            unreachable!(concat!(
                "EffectsWorld::free_step_sounds is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn play_step(
            &mut self,
            sounds: &mut crate::subsystems::effects::footsteps::StepSounds<Self>,
            pitch_offset: f32,
            volume_scale: f32,
        ) {
            unreachable!(concat!("EffectsWorld::play_step is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn play_plain_step(
            &mut self,
            sounds: &mut crate::subsystems::effects::footsteps::StepSounds<Self>,
        ) {
            unreachable!(concat!(
                "EffectsWorld::play_plain_step is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn play_step_variant(
            &mut self,
            sounds: &mut crate::subsystems::effects::footsteps::StepSounds<Self>,
            pitch_offset: f32,
            volume_scale: f32,
        ) {
            unreachable!(concat!(
                "EffectsWorld::play_step_variant is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn play_plain_step_variant(
            &mut self,
            sounds: &mut crate::subsystems::effects::footsteps::StepSounds<Self>,
        ) {
            unreachable!(concat!(
                "EffectsWorld::play_plain_step_variant is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn play_step_on(
            &mut self,
            sounds: &mut crate::subsystems::effects::footsteps::StepSounds<Self>,
            surface: i32,
        ) {
            unreachable!(concat!(
                "EffectsWorld::play_step_on is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn play_step_on_if_enabled(
            &mut self,
            sounds: &mut crate::subsystems::effects::footsteps::StepSounds<Self>,
            surface: i32,
        ) {
            unreachable!(concat!(
                "EffectsWorld::play_step_on_if_enabled is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn step_sound_for(
            &mut self,
            surface: i32,
            variant: bool,
        ) -> Option<bt_audio::sfx::footsteps::FootstepSound> {
            unreachable!(concat!(
                "EffectsWorld::step_sound_for is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn create_magic_effect(
            &mut self,
            actor: crate::actors::framework::array::ActorIndex,
            block: u32,
            count: i32,
            sprite: i16,
        ) {
            unreachable!(concat!(
                "EffectsWorld::create_magic_effect is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn free_magic_effect(
            &mut self,
            actor: crate::actors::framework::array::ActorIndex,
            block: u32,
        ) {
            unreachable!(concat!(
                "EffectsWorld::free_magic_effect is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn reset_magic_effect(
            &mut self,
            effect: &mut crate::subsystems::effects::mumbo_magic::effect::MagicEffect,
        ) {
            unreachable!(concat!(
                "EffectsWorld::reset_magic_effect is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn fade_in_magic_effect(
            &mut self,
            effect: &mut crate::subsystems::effects::mumbo_magic::effect::MagicEffect,
            spawn_time: f32,
        ) -> bool {
            unreachable!(concat!(
                "EffectsWorld::fade_in_magic_effect is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn update_magic_column(
            &mut self,
            effect: &mut crate::subsystems::effects::mumbo_magic::effect::MagicEffect,
            max_height: f32,
            radius: f32,
            first: i32,
            last: i32,
            centre: &bt_core::math::vec3::Vec3,
            offset: Option<&bt_core::math::vec3::Vec3>,
            rotation: Option<&bt_core::math::vec3::Vec3>,
        ) {
            unreachable!(concat!(
                "EffectsWorld::update_magic_column is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn update_magic_sphere(
            &mut self,
            effect: &mut crate::subsystems::effects::mumbo_magic::effect::MagicEffect,
            radius: f32,
            first: i32,
            last: i32,
            centre: &bt_core::math::vec3::Vec3,
            offset: Option<&bt_core::math::vec3::Vec3>,
            rotation: Option<&bt_core::math::vec3::Vec3>,
        ) {
            unreachable!(concat!(
                "EffectsWorld::update_magic_sphere is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn draw_magic_effect(
            &mut self,
            effect: &mut crate::subsystems::effects::mumbo_magic::effect::MagicEffect,
            gfx: &mut bt_render::gfx::display_list::DisplayList,
        ) {
            unreachable!(concat!(
                "EffectsWorld::draw_magic_effect is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn apply_magic_tint(
            &mut self,
            effect: &mut crate::subsystems::effects::mumbo_magic::effect::MagicEffect,
            gfx: &mut bt_render::gfx::display_list::DisplayList,
        ) {
            unreachable!(concat!(
                "EffectsWorld::apply_magic_tint is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn update_magic_effect(
            &mut self,
            effect: &mut crate::subsystems::effects::mumbo_magic::effect::MagicEffect,
        ) {
            unreachable!(concat!(
                "EffectsWorld::update_magic_effect is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn begin_magic_mode_0(
            &mut self,
            effect: &mut crate::subsystems::effects::mumbo_magic::effect::MagicEffect,
            duration: f32,
        ) {
            unreachable!(concat!(
                "EffectsWorld::begin_magic_mode_0 is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn begin_magic_mode_1(
            &mut self,
            effect: &mut crate::subsystems::effects::mumbo_magic::effect::MagicEffect,
            duration: f32,
        ) {
            unreachable!(concat!(
                "EffectsWorld::begin_magic_mode_1 is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn begin_magic_mode_2(
            &mut self,
            effect: &mut crate::subsystems::effects::mumbo_magic::effect::MagicEffect,
            duration: f32,
        ) {
            unreachable!(concat!(
                "EffectsWorld::begin_magic_mode_2 is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn begin_magic_mode_3(
            &mut self,
            effect: &mut crate::subsystems::effects::mumbo_magic::effect::MagicEffect,
            duration: f32,
        ) {
            unreachable!(concat!(
                "EffectsWorld::begin_magic_mode_3 is not called by ",
                $who
            ))
        }
    };
}

/// The `TransitWorld` methods of wave 4d's step 4d-0 (INTERFACE 5.2.1): every one is unreached in a test world.
#[allow(unused_macros)]
macro_rules! k0d_transit_world_stubs {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn warp_to(&mut self, map: crate::world::manager::MapId, exit: i32) {
            unreachable!(concat!("TransitWorld::warp_to is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn set_warp_lock(&mut self, lock: i32) {
            unreachable!(concat!(
                "TransitWorld::set_warp_lock is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn clear_warp_lock(&mut self) {
            unreachable!(concat!(
                "TransitWorld::clear_warp_lock is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn init_warps(&mut self) {
            unreachable!(concat!("TransitWorld::init_warps is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn entrance_marker(&mut self, entrance: i32) -> i32 {
            unreachable!(concat!(
                "TransitWorld::entrance_marker is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn chuffy_level(&mut self) -> crate::world::manager::LevelId {
            unreachable!(concat!(
                "TransitWorld::chuffy_level is not called by ",
                $who
            ))
        }
    };
}

/// The `CombatWorld` methods of wave 4d's step 4d-0 (INTERFACE 5.2.1): every one is unreached in a test world.
#[allow(unused_macros)]
macro_rules! k0d_combat_world_stubs {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn apply_hit(
            &mut self,
            victim: crate::actors::framework::markers::MarkerId,
            attacker: crate::actors::framework::markers::MarkerId,
            hit: crate::subsystems::combat::hit_table::HitMatch,
        ) {
            unreachable!(concat!("CombatWorld::apply_hit is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn init_hit_table(&mut self) {
            unreachable!(concat!(
                "CombatWorld::init_hit_table is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn match_hit(
            &mut self,
            attacker: crate::actors::framework::markers::MarkerId,
            target: crate::actors::framework::markers::MarkerId,
        ) -> crate::subsystems::combat::hit_table::HitMatch {
            unreachable!(concat!("CombatWorld::match_hit is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn resolve_matched_hit(
            &mut self,
            attacker: crate::actors::framework::markers::MarkerId,
            target: crate::actors::framework::markers::MarkerId,
            hit: crate::subsystems::combat::hit_table::HitMatch,
        ) -> bool {
            unreachable!(concat!(
                "CombatWorld::resolve_matched_hit is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn hit_player_response(
            &mut self,
            hit: crate::subsystems::combat::hit_table::HitMatch,
        ) -> i32 {
            unreachable!(concat!(
                "CombatWorld::hit_player_response is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn hit_health_counter(
            &mut self,
            hit: crate::subsystems::combat::hit_table::HitMatch,
        ) -> i32 {
            unreachable!(concat!(
                "CombatWorld::hit_health_counter is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn hit_knock_back(&mut self, hit: crate::subsystems::combat::hit_table::HitMatch) -> i32 {
            unreachable!(concat!(
                "CombatWorld::hit_knock_back is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn hit_player_damage(
            &mut self,
            hit: crate::subsystems::combat::hit_table::HitMatch,
        ) -> i32 {
            unreachable!(concat!(
                "CombatWorld::hit_player_damage is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn hit_damage(&mut self, hit: crate::subsystems::combat::hit_table::HitMatch) -> i32 {
            unreachable!(concat!("CombatWorld::hit_damage is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn hit_reward(&mut self, hit: crate::subsystems::combat::hit_table::HitMatch) -> i32 {
            unreachable!(concat!("CombatWorld::hit_reward is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn drops_reward(&mut self, actor: crate::actors::framework::array::ActorIndex) -> bool {
            unreachable!(concat!("CombatWorld::drops_reward is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn search_homing_target(
            &mut self,
            projectile: crate::actors::framework::array::ActorIndex,
            homing: &mut crate::subsystems::combat::homing::Homing,
            velocity: &bt_core::math::vec3::Vec3,
            length: f32,
            radius: f32,
        ) {
            unreachable!(concat!(
                "CombatWorld::search_homing_target is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn steer_homing(
            &mut self,
            projectile: crate::actors::framework::array::ActorIndex,
            homing: &mut crate::subsystems::combat::homing::Homing,
            velocity: &mut bt_core::math::vec3::Vec3,
        ) {
            unreachable!(concat!("CombatWorld::steer_homing is not called by ", $who))
        }
        #[allow(unused_variables)]
        fn shatter_ice_block(
            &mut self,
            block: crate::actors::framework::markers::MarkerId,
            pieces: i32,
        ) {
            unreachable!(concat!(
                "CombatWorld::shatter_ice_block is not called by ",
                $who
            ))
        }
    };
}

/// The `TransformationsWorld` methods of wave 4d's step 4d-0 (INTERFACE 5.2.1): every one is unreached in a test world.
#[allow(unused_macros)]
macro_rules! k0d_transformations_world_stubs {
    ($who:literal) => {
        #[allow(unused_variables)]
        fn snowball_scale(&mut self, player: crate::actors::player::PlayerSlot) -> f32 {
            unreachable!(concat!(
                "TransformationsWorld::snowball_scale is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn snowball_size_for_health(&mut self, player: crate::actors::player::PlayerSlot) -> f32 {
            unreachable!(concat!(
                "TransformationsWorld::snowball_size_for_health is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn spawn_snowball_debris(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "TransformationsWorld::spawn_snowball_debris is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn spawn_van_step_dust(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "TransformationsWorld::spawn_van_step_dust is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn spawn_washer_step_dust(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "TransformationsWorld::spawn_washer_step_dust is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn enter_mumbo_session(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "TransformationsWorld::enter_mumbo_session is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn leave_mumbo_session(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "TransformationsWorld::leave_mumbo_session is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn answer_mumbo_interrupt(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "TransformationsWorld::answer_mumbo_interrupt is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn start_clockwork_fuse(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "TransformationsWorld::start_clockwork_fuse is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn stop_clockwork_fuse_music(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "TransformationsWorld::stop_clockwork_fuse_music is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn explode_clockwork_kazooie(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "TransformationsWorld::explode_clockwork_kazooie is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn enter_clockwork_session(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "TransformationsWorld::enter_clockwork_session is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn leave_clockwork_session(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "TransformationsWorld::leave_clockwork_session is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn update_clockwork_session(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "TransformationsWorld::update_clockwork_session is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn clockwork_fits_at(&mut self, position: &bt_core::math::vec3::Vec3) -> bool {
            unreachable!(concat!(
                "TransformationsWorld::clockwork_fits_at is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn start_goliath_timer(&mut self, player: crate::actors::player::PlayerSlot) {
            unreachable!(concat!(
                "TransformationsWorld::start_goliath_timer is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn large_trex_roar_reaches(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            target: &bt_core::math::vec3::Vec3,
        ) -> bool {
            unreachable!(concat!(
                "TransformationsWorld::large_trex_roar_reaches is not called by ",
                $who
            ))
        }
        #[allow(unused_variables)]
        fn small_trex_roar_reaches(
            &mut self,
            player: crate::actors::player::PlayerSlot,
            target: &bt_core::math::vec3::Vec3,
        ) -> bool {
            unreachable!(concat!(
                "TransformationsWorld::small_trex_roar_reaches is not called by ",
                $who
            ))
        }
    };
}
