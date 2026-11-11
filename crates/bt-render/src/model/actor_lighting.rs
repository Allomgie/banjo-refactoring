//! The lighting of an actor's model at draw time: which of the renderer's
//! lighting modes the model is drawn with, and the lights that are gathered
//! for it.
//!
//! Ported from `core2/1EE0310.c` (decomp `dd255b2`): 6 of its 8 functions
//! (the two that are dropped are listed below; the TU's last function is the
//! colour scaling helper that its K&R definition hides from the dossier).
//!
//! # What the original does
//!
//! Before an actor's model is drawn, `func_80106A98` (from the actor draw,
//! `core2/1EDAEA0.c`) picks how the renderer lights it through the render
//! callbacks of [`DrawSettings::set_render_callbacks`]:
//!
//! - an actor with `count` lights: mode 3 when the actor's mode is negative,
//!   mode 2 when the actor is flat-lit, otherwise mode 1 with the lights
//!   [`ActorLighting::gather_lights`] collected, or with `count` (negated for
//!   an actor flagged negative) when no collector is used, if the model has
//!   vertex normals (otherwise the actor's lights are turned off);
//! - an actor without lights that is active: the plain colour of the actor
//!   ([`DrawSettings::set_env_color`]).
//!
//! `func_80106C4C` fills the light collector: the ambient light of the floor
//! tinted by the actor's fade colour, the map's point lights around the
//! model's centre, and, for an actor with room left and the `special` flag,
//! one more light made of the ambient light. The collector (6 lights) is
//! created when it is first asked for and freed with the actor system.
//!
//! | Original | Rust |
//! |---|---|
//! | `D_80136EF0` | [`ActorLighting::collector`] |
//! | `func_80106A28` | [`ActorLighting::release`] |
//! | `func_80106A98` | [`ActorLighting::choose_lighting_mode`] |
//! | `func_80106C08` | [`ActorLighting::collector_or_create`] |
//! | `func_80106C4C` | [`ActorLighting::gather_lights`] |
//! | `func_80106D60` | [`ActorLighting::set_floor_ambient`] |
//! | the colour scaling helper | [`scale_color`] |
//!
//! # Not ported
//!
//! `func_80106A20` has an empty body and `func_80106A60` hands the collector
//! to the heap defragmentation (D-20, ARCHITECTURE §5); both are dropped with
//! their calls in the actor system's set-up and defragmentation.
//!
//! # Equivalence decisions
//!
//! - **The light collector** (`core2/1E8CC00.c`, `bt_render::lighting`, not
//!   ported yet) and the other parts of the game that this asks (the
//!   actor's fade colour, the model's centre, the floor's ambient light, the
//!   instance's packed vertices) are asked through
//!   [`ActorLightingEnvironment`], in the original's order. A light is
//!   [`LightCollector`]-owned: the port only needs the radius of the first.
//! - **The actor** is [`ActorLightingState`]: the fields of the actor's
//!   bitfields and colour that these functions read (and the two they
//!   clear). The original reads them through a local struct view of the
//!   actor; the bit positions are in the adapter of the oracle.
//! - **The colour scaling** multiplies each channel as a signed 32-bit
//!   number and shifts right by 8 (arithmetic), so the product wraps.
//! - **Unused argument.** `func_80106D60` takes the actor and does not use
//!   it; the port leaves it out.
//! - **Return type.** `func_80106A28` is declared `int` and has no `return`;
//!   no caller reads a value (assumption A).

use bt_assets::model::{Model, Section};

use super::settings::{DrawSettings, ModelAddress};

/// The number of lights the collector of the actors holds.
pub const ACTOR_LIGHT_COUNT: i32 = 6;

/// The radius of the light made from the ambient light when no point light
/// was found.
pub const AMBIENT_LIGHT_RADIUS: f32 = 500.0;

/// The handle of the light collector of the actors (the original's
/// pointer), which `bt_render::lighting` owns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LightCollector(pub u32);

/// What an actor's lighting reads of the actor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ActorLightingState {
    /// The actor's model id (the instance cache's key).
    pub id: i16,
    /// The model is lit flat.
    pub flat: bool,
    /// The lights count as negative: the callbacks get the negated count.
    pub negative: bool,
    /// The number of lights the actor takes, 0 to 3.
    pub count: u8,
    /// The actor's lighting is on.
    pub active: bool,
    /// The actor takes one more light made of the ambient light.
    pub special: bool,
    /// The actor's mode; negative selects the lighting mode 3.
    pub mode: i16,
    /// The actor's plain colour and alpha.
    pub color: [u8; 4],
}

/// What the lighting of an actor asks of the rest of the game. The methods
/// stand for functions of other modules, called in the original's order;
/// their documents name the originals.
pub trait ActorLightingEnvironment {
    /// The packed vertices of the actor's instance (the original's
    /// `func_80100AC4`, the instance cache of `core2/1ED9D70.c`).
    fn packed_vertices(&mut self, actor_id: i16) -> Option<ModelAddress>;
    /// The tint of the actor's fade effect (the original's
    /// `_subaddiefade_entrypoint_9`).
    fn fade_tint(&mut self, actor: &ActorLightingState) -> [i32; 3];
    /// Makes a light collector for `capacity` lights (the original's
    /// `func_800B3310`).
    fn create_collector(&mut self, capacity: i32) -> LightCollector;
    /// Frees the collector (the original's `func_800B3370`).
    fn free_collector(&mut self, collector: LightCollector);
    /// The ambient light of the floor under the camera (the original's
    /// `func_800C87B8`).
    fn floor_ambient(&mut self) -> [i32; 3];
    /// Sets the collector's ambient light (the original's `func_800B38A8`).
    fn set_collector_ambient(&mut self, collector: LightCollector, ambient: &[i32; 3]);
    /// The centre of the actor's model and the radius around it (the
    /// original's `func_80103F38`).
    fn model_centre_and_radius(&mut self, actor: &ActorLightingState) -> ([f32; 3], f32);
    /// Gathers the map's point lights within `radius` of `centre` into the
    /// collector and returns how many (the original's `func_800B3494`).
    fn gather_point_lights(
        &mut self,
        collector: LightCollector,
        centre: &[f32; 3],
        radius: f32,
    ) -> i32;
    /// The radius of the first light of the collector (the original's
    /// `func_800B37A4`, which returns the lights' range, of which the
    /// first light's `radius` is read).
    fn first_light(&mut self, collector: LightCollector) -> FirstLight;
    /// The ambient light and the light made of it for an actor with room
    /// for another light (the original's `func_800C8960`).
    fn ambient_light(&mut self) -> ([i32; 3], [i32; 3]);
    /// Adds a light of the given colours and radius to the collector (the
    /// original's `func_800B36C0`).
    fn add_light(
        &mut self,
        collector: LightCollector,
        light_colour: &[i32; 3],
        ambient: &[i32; 3],
        radius: f32,
    );
}

/// What `func_800B37A4` hands over: the place of the first light, whose
/// radius is read only if a point light was found, and the range's other
/// end (which nothing reads).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FirstLight {
    /// The first light's radius; read only when point lights were found.
    pub radius: f32,
}

/// Each channel of `color` times the channel of `scale`, shifted right by 8:
/// the colour scaled by `scale / 256`.
#[doc(alias = "func_80106DA4")]
pub fn scale_color(color: &mut [i32; 3], scale: &[i32; 3]) {
    for (channel, factor) in color.iter_mut().zip(scale) {
        *channel = channel.wrapping_mul(*factor) >> 8;
    }
}

/// The light collector the actors' lighting uses, and the functions that fill it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ActorLighting {
    /// The light collector, once it is made (`D_80136EF0`).
    #[doc(alias = "D_80136EF0")]
    pub collector: Option<LightCollector>,
}

impl ActorLighting {
    /// Frees the collector, if there is one.
    #[doc(alias = "func_80106A28")]
    pub fn release(&mut self, environment: &mut impl ActorLightingEnvironment) {
        if let Some(collector) = self.collector.take() {
            environment.free_collector(collector);
        }
    }

    /// The collector, made for [`ACTOR_LIGHT_COUNT`] lights if there is none.
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_80106C08")]
    pub fn collector_or_create(
        &mut self,
        environment: &mut impl ActorLightingEnvironment,
    ) -> LightCollector {
        *self
            .collector
            .get_or_insert_with(|| environment.create_collector(ACTOR_LIGHT_COUNT))
    }

    /// Sets the collector's ambient light from the floor's, tinted with
    /// `color` (the actor's fade colour).
    #[doc(alias = "func_80106D60")]
    pub fn set_floor_ambient(
        &mut self,
        environment: &mut impl ActorLightingEnvironment,
        collector: LightCollector,
        color: &[i32; 3],
    ) {
        let mut ambient = environment.floor_ambient();
        scale_color(&mut ambient, color);
        environment.set_collector_ambient(collector, &ambient);
    }

    /// Gathers the lights around the actor's model into the collector and
    /// returns it; none (0) for an actor whose lighting is off.
    #[doc(alias = "func_80106C4C")]
    pub fn gather_lights(
        &mut self,
        actor: &ActorLightingState,
        environment: &mut impl ActorLightingEnvironment,
    ) -> Option<LightCollector> {
        if !actor.active {
            return None;
        }
        let color = environment.fade_tint(actor);
        let collector = self.collector_or_create(environment);
        self.set_floor_ambient(environment, collector, &color);
        let (centre, radius) = environment.model_centre_and_radius(actor);
        let light_count = environment.gather_point_lights(collector, &centre, radius);
        let first = environment.first_light(collector);
        if light_count < i32::from(actor.count) && actor.special {
            let (mut ambient, light_colour) = environment.ambient_light();
            scale_color(&mut ambient, &color);
            let radius = if light_count != 0 {
                first.radius
            } else {
                AMBIENT_LIGHT_RADIUS
            };
            environment.add_light(collector, &light_colour, &ambient, radius);
        }
        Some(collector)
    }

    /// Chooses the lighting mode of the actor's model and sets the
    /// renderer's callbacks and the instance's vertices for it.
    ///
    /// `model` is the actor's model, whose vertex normals the light mode needs: without
    /// them the actor's lights are turned off.
    #[doc(alias = "func_80106A98")]
    pub fn choose_lighting_mode(
        &mut self,
        actor: &mut ActorLightingState,
        model: &Model,
        settings: &mut DrawSettings,
        environment: &mut impl ActorLightingEnvironment,
    ) {
        let alpha = i32::from(actor.color[3]);
        if actor.count != 0 {
            if i32::from(actor.mode) >> 15 != 0 {
                settings.set_render_callbacks(3, i32::from(actor.count), 0, alpha);
                settings.set_packed_vertices(environment.packed_vertices(actor.id));
                return;
            }
            if actor.flat {
                settings.set_render_callbacks(2, i32::from(actor.count), 0, alpha);
                settings.set_packed_vertices(environment.packed_vertices(actor.id));
                return;
            }
            let lights = self.gather_lights(actor, environment);
            if model.section_offset(Section::VertexNormals).is_none() {
                actor.count = 0;
                actor.negative = false;
                return;
            }
            match lights {
                Some(collector) => {
                    settings.set_render_callbacks(1, 0, collector.0 as i32, alpha);
                }
                None => {
                    let count = i32::from(actor.count);
                    let count = if actor.negative { -count } else { count };
                    settings.set_render_callbacks(1, count, 0, alpha);
                }
            }
            settings.set_packed_vertices(environment.packed_vertices(actor.id));
            return;
        }
        if actor.active {
            settings.set_env_color(
                u32::from(actor.color[0]),
                u32::from(actor.color[1]),
                u32::from(actor.color[2]),
                alpha,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_colour_is_scaled_by_a_256th_of_the_factor_with_an_arithmetic_shift() {
        let mut color = [256, -256, 100];
        scale_color(&mut color, &[128, 128, 256]);
        assert_eq!(color, [128, -128, 100]);
        let mut color = [-1, i32::MAX, 3];
        scale_color(&mut color, &[1, 2, -300]);
        // -1 >> 8 = -1; MAX * 2 wraps to -2, >> 8 = -1; 3 * -300 = -900 >> 8 = -4.
        assert_eq!(color, [-1, -1, -4]);
    }
}
