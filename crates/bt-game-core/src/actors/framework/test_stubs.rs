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

/// The unreached `SpatialWorld` methods but the two of the cube props'
/// ranges (`prop_range`, `prop_range_mut`): a test world gives those itself
/// (the framework's cube props are real since step bridge-B3 of wave 4a).
macro_rules! unreached_spatial_world_rest_but_props_with_id {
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
        unreached_spatial_extras_but_props_with_id!($who);
    };
}

macro_rules! unreached_spatial_world_rest {
    ($who:literal) => {
        unreached_props_with_id!($who);
        unreached_spatial_world_rest_but_props_with_id!($who);
    };
}

macro_rules! unreached_spatial_world_but_props_with_id {
    ($who:literal) => {
        unreached_spatial_world_rest_but_props_with_id!($who);
        unreached_zone_methods!($who);
    };
}

macro_rules! unreached_spatial_world {
    ($who:literal) => {
        unreached_spatial_world_rest!($who);
        unreached_zone_methods!($who);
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

macro_rules! unreached_props_with_id {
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

macro_rules! unreached_spatial_extras_rest {
    ($who:literal) => {
        unreached_props_with_id!($who);
        unreached_spatial_extras_but_props_with_id!($who);
    };
}

macro_rules! unreached_spatial_extras_but_props_with_id {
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
    };
}

/// The zone and cube set-up methods of `SpatialWorld` (the map's start and end).
macro_rules! unreached_zone_methods {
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

macro_rules! unreached_spatial_extras {
    ($who:literal) => {
        unreached_spatial_extras_rest!($who);
        unreached_zone_methods!($who);
    };
}

macro_rules! unreached_player_rest {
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
    };
}

/// The taxi pack methods of `PlayerWorld` (the map's start and end).
macro_rules! unreached_taxi_pack {
    ($who:literal) => {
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

macro_rules! unreached_player_world {
    ($who:literal) => {
        unreached_player_rest!($who);
        unreached_taxi_pack!($who);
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
            fn draw_model(
                &mut self,
                list: &mut bt_render::gfx::display_list::DisplayList,
                position: &bt_core::math::vec3::Vec3,
                rotation: &bt_core::math::vec3::Vec3,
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
        }
    };
}

macro_rules! unreached_physics_world {
    ($world:ty, $who:literal) => {
        impl crate::actors::framework::world::PhysicsWorld for $world {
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
    };
}
