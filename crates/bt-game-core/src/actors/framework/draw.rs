//! The kind's draw hook and the actors' entry into the draw (`core2/1EE27C0.c`
//! and `core2/1EE4020.c`): wave 4a, group 3 (`damage_targets.md`, §6). Step
//! K0-D declared the hook's type; this step ports the functions of the plan's
//! rest: the two empty hooks `func_8010A730` ([`draw_nothing`]) and
//! `func_8010A73C` ([`draw_nothing_with_model`]), `func_8010A764`
//! ([`draw_with_kind`]), `func_8010A79C` ([`draw_actor`]), the fill of the
//! scene's draw lists `func_8010A874` ([`collect_actors_for_draw`]), the two
//! accessors of the marker's draw layers `func_8010A828`
//! ([`set_target_classes`]) and `func_8010A848` ([`target_classes`]) and
//! `func_8010A85C` ([`BehaviourFlags::set_draw_mode`]). The draw of an actor's
//! model (`func_801015D0` and its neighbours, group 1) is in
//! [`model_draw`](super::model_draw).
//!
//! - **Which original global became which field.** The marker's target
//!   classes are the draw layers of the scene (Q-g3-1, [`DrawLayerMask`], bits
//!   8 to 1 of the marker's word +0x28); the original's seven draw lists
//!   (`D_80132E80`) are the scene's, reached through
//!   [`SceneWorld::clear_draw_lists`] and [`SceneWorld::add_to_draw_list`]. The
//!   draw mode is the low nibble of the behaviour word.
//! - **Equivalence decisions.** Where the original passes the reference point
//!   to `func_800EB3D0` by pointer, the port passes one value for all calls of
//!   a pass. `set_target_classes` and `target_classes` are free functions
//!   here, not in `markers.rs` (the plan's §6): the step may not edit shared
//!   files.
//! - **\[D\]** The decompilation declares `func_8010A73C` as returning an `int`
//!   without a `return`; it ends with the call of `func_801039E4`, so the
//!   result register holds the model's asset. No caller uses it (the plan's
//!   C19), and the port drops it.
//! - **\[D\]** `func_8010A874` takes a parameter that the decompilation reuses
//!   as the loop's variable: its caller (`core2/1E96E60.c`) passes a
//!   pointer the function never reads, and the port has no parameter.
//! - **\[A\]** A drawn marker has its prop (the original passes the field on
//!   to the list's insertion without a test); the port panics for a marker
//!   without one.
//! - The bridge: [`draw_actor`] replaced `PhysicsWorld::draw_actor`; step
//!   bridge-B2 of wave 4a switched the call site of `markers::draw_actor` and
//!   removed the method.

use super::array::{ActorCursor, ActorIndex};
use super::flags::BehaviourFlags;
use super::kind::actor_info;
use super::kit::zone::environment_zone_flag;
use super::markers::MarkerId;
use super::model::model_of;
use super::resources::ResourceWorld;
use super::world::{ActorWorld, Framework, SceneWorld, ViewWorld};
use crate::world::scene::{DrawLayer, DrawLayerMask};
use bt_render::gfx::display_list::DisplayList;

/// The draw hook of a kind (descriptor +0x14): the actor and the frame's
/// display list.
pub type DrawHook<W> = fn(&mut W, ActorIndex, &mut DisplayList);

/// The marker of an actor.
///
/// # Panics
///
/// If the actor has no marker (the original reads through the NULL pointer).
#[track_caller]
fn marker_of(framework: &Framework, actor: ActorIndex) -> MarkerId {
    framework
        .actors
        .get(actor)
        .marker
        .expect("the draw functions need an actor with a marker")
}

/// The draw hook of the kinds that draw nothing: does nothing.
#[doc(alias = "func_8010A730")]
pub fn draw_nothing<W>(_world: &mut W, _actor: ActorIndex, _list: &mut DisplayList) {}

/// The draw hook of the kinds that draw nothing but keep their model
/// loaded: asks for the actor's model ([`model_of`]) and drops the result.
///
/// # Panics
///
/// If the actor has no marker, and as [`model_of`].
#[doc(alias = "func_8010A73C")]
pub fn draw_nothing_with_model<W: ResourceWorld>(
    world: &mut W,
    actor: ActorIndex,
    _list: &mut DisplayList,
) {
    let marker = marker_of(world.framework(), actor);
    let _ = model_of(world, marker);
}

/// Draws an actor through its kind's draw hook, without a test of the actor's
/// state: the way a kind draws another actor it keeps.
///
/// # Panics
///
/// If the actor has no kind, or its kind has no draw hook (the original calls
/// through the NULL pointer).
#[doc(alias = "func_8010A764")]
pub fn draw_with_kind<W: ActorWorld>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    let hook = actor_info(world, actor)
        .draw
        .expect("draw_with_kind: the kind has a draw hook");
    hook(world, actor, list);
}

/// Draws an actor through its kind's draw hook if it has been activated, is
/// not marked for deletion and is visible (tested in this order).
///
/// # Panics
///
/// As [`draw_with_kind`], when the actor is drawn.
#[doc(alias = "func_8010A79C")]
pub fn draw_actor<W: ActorWorld>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    let this = world.actors().get(actor);
    if this.activity.activated() && !this.lifecycle.pending_delete() && this.lifecycle.visible() {
        draw_with_kind(world, actor, list);
    }
}

/// Replaces the draw layers of the actor's marker by `classes` (the low eight
/// bits; bits 8 to 1 of the marker's word +0x28, the other bits stay).
///
/// # Panics
///
/// If the actor has no marker.
#[doc(alias = "func_8010A828")]
pub fn set_target_classes(framework: &mut Framework, actor: ActorIndex, classes: DrawLayerMask) {
    let marker = marker_of(framework, actor);
    framework
        .markers
        .get_mut(marker)
        .packed
        .set_target_classes(classes);
}

/// The draw layers of the actor's marker (the eight bits stored; seven are
/// read by the fill of the draw lists).
///
/// # Panics
///
/// If the actor has no marker.
#[doc(alias = "func_8010A848")]
pub fn target_classes(framework: &Framework, actor: ActorIndex) -> DrawLayerMask {
    let marker = marker_of(framework, actor);
    framework.markers.get(marker).packed.draw_layers()
}

impl BehaviourFlags {
    /// Stores the low four bits of `mode` as the draw mode (bits 3 to 0 of the
    /// behaviour word); the other bits stay.
    #[doc(alias = "func_8010A85C")]
    pub fn set_draw_mode(&mut self, mode: i32) {
        self.0 = (self.0 & !0xF) | (mode as u32 & 0xF);
    }
}

/// Fills the scene's seven draw lists with the props of the actors: empties
/// the lists, then goes through the actors from the last to the first, and for
/// each actor whose marker has a model, that is visible and is not in an
/// environment zone the frame leaves out (a zone of 0 is always in), adds the
/// marker's prop to the list of each draw layer the marker is in, layers
/// ascending, with the camera's grid position as the reference point.
///
/// # Panics
///
/// If an actor has no marker, or a marker that is drawn has no prop.
#[doc(alias = "func_8010A874")]
pub fn collect_actors_for_draw<W>(world: &mut W)
where
    W: ActorWorld + SceneWorld + ViewWorld,
{
    world.clear_draw_lists();
    let reference = world.camera_grid_position();
    let mut cursor = ActorCursor::default();
    let mut next = world.actors().last(&mut cursor);
    while let Some(actor) = next {
        let marker = marker_of(world.framework(), actor);
        let this = world.actors().get(actor);
        let zone = this.presentation.environment_zone();
        let mut drawn = world.markers().get(marker).model != 0 && this.lifecycle.visible();
        if drawn && zone != 0 {
            drawn = environment_zone_flag(world, actor) != 0;
        }
        if drawn {
            let marker = world.markers().get(marker);
            let prop = marker
                .prop
                .expect("collect_actors_for_draw: a drawn marker has its prop");
            let layers = marker.packed.draw_layers();
            for index in 0..DrawLayer::COUNT {
                let layer = DrawLayer(index as u8);
                if layers.contains(layer) {
                    world.add_to_draw_list(prop, layer, &reference);
                }
            }
        }
        next = world.actors().previous(&mut cursor);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::framework::array::{Actor, Actors};
    use crate::actors::framework::kind::{ActorId, ActorInfo, KindRef};
    use crate::actors::framework::props::CubePropRef;
    use crate::actors::framework::world::Framework;
    use bt_core::math::vec3::{ShortVec3, Vec3};

    /// A world of a few actors that logs what the draw functions call.
    #[derive(Default)]
    struct Drawing {
        framework: Framework,
        info: ActorInfo<Drawing>,
        zone_flag: u8,
        log: Vec<String>,
    }

    impl ActorWorld for Drawing {
        fn framework(&self) -> &Framework {
            &self.framework
        }
        fn framework_mut(&mut self) -> &mut Framework {
            &mut self.framework
        }
        fn kind_info(&mut self, _: KindRef) -> &ActorInfo<Self> {
            self.log.push("kind".into());
            &self.info
        }
        fn kind_of(&mut self, _: ActorId) -> Option<KindRef> {
            unreachable!("the draw asks no kind of an id")
        }
    }

    impl SceneWorld for Drawing {
        k0d_map_has_lens_flare_unreached!("the K0-D additions");
        k0d_scene_world_stubs!("the K0-D additions");
        fn map_has_zones(&mut self) -> bool {
            unreachable!("the draw does not ask whether the map has zones")
        }
        fn environment_zone_at(&mut self, _: &Vec3, _: u8) -> u8 {
            unreachable!("the draw does not look a zone up")
        }
        fn environment_zone_flag(&mut self, zone: u8) -> u8 {
            self.log.push(format!("zone {zone}"));
            self.zone_flag
        }
        fn map_light_state(&mut self) -> i32 {
            unreachable!("the draw does not ask the light")
        }
        fn far_distance(&mut self) -> i32 {
            unreachable!("the draw does not ask the far distance")
        }
        fn init_draw_lists(&mut self) {
            unreachable!("the fill does not make the lists")
        }
        fn free_draw_lists(&mut self) {
            unreachable!("the fill does not free the lists")
        }
        fn clear_draw_lists(&mut self) {
            self.log.push("clear".into());
        }
        fn add_to_draw_list(&mut self, prop: CubePropRef, layer: DrawLayer, at: &ShortVec3) {
            self.log.push(format!(
                "add {} {} at {} {} {}",
                prop.0, layer.0, at.x, at.y, at.z
            ));
        }
    }

    impl ViewWorld for Drawing {
        #[allow(unused_variables)]
        fn camera_position(&mut self) -> bt_core::math::vec3::Vec3 {
            unreachable!("ViewWorld::camera_position is not called by the K0-D test world")
        }
        k0d_view_world_stubs!("the K0-D additions");
        fn camera_grid_position(&mut self) -> ShortVec3 {
            self.log.push("camera".into());
            ShortVec3 { x: 1, y: -2, z: 3 }
        }
        fn camera_yaw(&mut self) -> f32 {
            unreachable!("the fill does not ask the yaw")
        }
        fn current_view_rotation(&mut self) -> bt_core::math::vec3::Vec3 {
            unreachable!("ViewWorld::current_view_rotation is not called by the K0-D test world")
        }
        fn current_view_sees_sphere(&mut self, _: &bt_core::math::vec3::Vec3, _: f32) -> bool {
            unreachable!("ViewWorld::current_view_sees_sphere is not called by the K0-D test world")
        }
    }

    fn hook(world: &mut Drawing, actor: ActorIndex, _: &mut DisplayList) {
        world.log.push(format!("draw {}", actor.0));
    }

    /// `count` actors, actor `i` with marker `i`; the marker's model, prop
    /// and layers are set by `set`.
    fn world(
        count: u8,
        set: impl Fn(u8, &mut Actor, &mut crate::actors::framework::Marker),
    ) -> Drawing {
        let mut world = Drawing::default();
        world.info.draw = Some(hook);
        let mut actors = Vec::new();
        for i in 0..count {
            let mut actor = Actor {
                marker: Some(MarkerId(i)),
                kind: Some(KindRef(0)),
                ..Actor::default()
            };
            let marker = world.framework.markers.get_mut(MarkerId(i));
            marker.set_actor_index(ActorIndex(usize::from(i)));
            set(i, &mut actor, marker);
            actors.push(actor);
        }
        world.framework.actors = Actors::from_actors(actors);
        world
    }

    #[test]
    fn an_actor_is_drawn_only_when_activated_not_deleted_and_visible() {
        for bits in 0..8u32 {
            let mut world = world(1, |_, actor, _| {
                actor.activity.set_activated(bits & 1 != 0);
                actor.lifecycle.set_pending_delete(bits & 2 != 0);
                actor.lifecycle.set_visible(bits & 4 != 0);
            });
            draw_actor(&mut world, ActorIndex(0), &mut DisplayList::default());
            let drawn = world.log.iter().any(|line| line == "draw 0");
            assert_eq!(drawn, bits == 0b101, "bits {bits:#b}");
        }
    }

    #[test]
    fn the_kinds_hook_is_asked_for_once_and_called_with_the_actor() {
        let mut world = world(2, |_, _, _| {});
        draw_with_kind(&mut world, ActorIndex(1), &mut DisplayList::default());
        assert_eq!(world.log, ["kind", "draw 1"]);
    }

    #[test]
    #[should_panic(expected = "draw_with_kind: the kind has a draw hook")]
    fn a_kind_without_a_draw_hook_stops() {
        let mut world = world(1, |_, _, _| {});
        world.info.draw = None;
        draw_with_kind(&mut world, ActorIndex(0), &mut DisplayList::default());
    }

    #[test]
    fn the_layers_are_the_eight_bits_above_bit_zero_of_the_markers_word() {
        let mut world = world(1, |_, _, marker| marker.packed.0 = 0xFFFF_FFFF_FFFF_FFFF);
        assert_eq!(
            target_classes(&world.framework, ActorIndex(0)),
            DrawLayerMask(0xFF)
        );
        set_target_classes(&mut world.framework, ActorIndex(0), DrawLayerMask(0x5A));
        let packed = world.framework.markers.get(MarkerId(0)).packed.0;
        assert_eq!(packed, 0xFFFF_FFFF_FFFF_FEB5);
        assert_eq!(
            target_classes(&world.framework, ActorIndex(0)),
            DrawLayerMask(0x5A)
        );
    }

    #[test]
    fn the_fill_goes_from_the_last_actor_to_the_first_and_layers_ascend() {
        let mut world = world(3, |i, actor, marker| {
            marker.model = 7;
            marker.prop = Some(CubePropRef(100 + u16::from(i)));
            marker.packed.set_target_classes(DrawLayerMask(match i {
                0 => 0b1000_0101,
                1 => 0b0000_0010,
                _ => 0b0100_0000,
            }));
            actor.lifecycle.set_visible(true);
        });
        collect_actors_for_draw(&mut world);
        assert_eq!(
            world.log,
            [
                "clear",
                "camera",
                "add 102 6 at 1 -2 3",
                "add 101 1 at 1 -2 3",
                "add 100 0 at 1 -2 3",
                "add 100 2 at 1 -2 3",
            ]
        );
    }

    #[test]
    fn the_fill_skips_markers_without_a_model_and_invisible_actors_and_asks_the_zone() {
        let mut world = world(4, |i, actor, marker| {
            marker.model = if i == 0 { 0 } else { 0xFFFF };
            marker.prop = Some(CubePropRef(u16::from(i)));
            marker.packed.set_target_classes(DrawLayerMask(0x02));
            actor.lifecycle.set_visible(i != 1);
            if i >= 2 {
                actor.presentation.set_environment_zone(5 + i);
            }
        });
        world.zone_flag = 0;
        collect_actors_for_draw(&mut world);
        // Actor 3 and 2 ask their zones (answered 0: left out), 1 is
        // invisible and 0 has no model: no zone is asked for them.
        assert_eq!(world.log, ["clear", "camera", "zone 8", "zone 7"]);
        world.log.clear();
        world.zone_flag = 1;
        collect_actors_for_draw(&mut world);
        assert_eq!(
            world.log,
            [
                "clear",
                "camera",
                "zone 8",
                "add 3 1 at 1 -2 3",
                "zone 7",
                "add 2 1 at 1 -2 3"
            ]
        );
    }

    #[test]
    fn the_draw_mode_is_the_low_nibble_of_the_behaviour_word() {
        let mut flags = BehaviourFlags(0xFFFF_FFF0);
        flags.set_draw_mode(0x3A);
        assert_eq!(flags.0, 0xFFFF_FFFA);
        flags.set_draw_mode(-1);
        assert_eq!(flags.0, 0xFFFF_FFFF);
        flags.set_draw_mode(16);
        assert_eq!(flags.0, 0xFFFF_FFF0);
    }
}
