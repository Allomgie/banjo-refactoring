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
    };
}
