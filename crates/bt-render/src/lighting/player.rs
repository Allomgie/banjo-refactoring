//! The player's lighting: the floor tint of its model and its query of the
//! lights around it.
//!
//! Ported from `core2/1E7B250.c` (7 functions) and `core2/1E7BAB0.c` (10 of
//! 11, decomp `dd255b2`). `func_800A266C`, which hands the player's light
//! set to the heap defragmentation, is dropped: Rust ownership replaces the
//! heap (D-20).
//!
//! # What the original does
//!
//! The player model is lit from two blocks the player state points to.
//!
//! The *floor tint* (`PlayerState + 0x108`, 0x10 bytes: a mode, the previous
//! mode, and a smoothed colour of three floats) is the colour of the floor
//! under the player. Every frame the tint moves towards a target colour by
//! 40 per channel (`func_800A2060`). The target is white in mode 0, the held
//! colour in mode 3, and otherwise the colour of the floor triangle under
//! the player when the player has one (`func_800A1968`): the vertex colours
//! of the triangle interpolated at the player's position (or the one colour,
//! if the three are equal), faded towards white with the height above the
//! floor, scaled by the fade effect's tint, and then mapped to the range
//! from an ambient floor of 50 (mode 1), 200 or 250 to 255, as grey if the
//! floor is flagged as dark.
//!
//! The *light query* (`PlayerState + 0xB4`, 0x14 bytes: a limit of lights,
//! an enable flag, an active flag, a once-per-frame guard, a light set and a
//! smoothed colour) is the player's own dynamic lighting. A per-map table
//! says how many lights the map allows and whether the player is lit by
//! them. When it is active, each frame the player's model gathers the map's
//! lights around the player into the light set (`func_800B3494`), adds the
//! map's directional light tinted by the floor tint if there is room,
//! and moves the colour of the nearest light towards the stored colour by 40
//! per channel (`func_800A235C`); the model renderer then lights the model
//! with the set (`func_800DF660`). When it is not active, the model gets
//! the floor tint as a flat environment colour (`func_800DF5D8`).
//!
//! # Rust shape
//!
//! [`FloorTint`] and [`PlayerLightQuery`] are the two blocks; the player is
//! not an argument, the caller owns the blocks. What the original asks of the
//! rest of the game (the floor triangle, the fade effect, the map number and
//! the player's position) goes through [`FloorTintEnvironment`] and
//! [`PlayerLightingEnvironment`]; the model renderer's settings
//! (`bt_render::model::settings`, ported) are an argument. The two per-map
//! tables (`D_80119260`, `D_80119270`) are initialised data of the build:
//! arguments.
//!
//! # Equivalence decisions
//!
//! - **The light set's address.** The light query hands the model renderer
//!   the address of its set as a callback argument. The port keeps that
//!   address ([`OwnedLightSet::handle`]) as the owner assigned it when the set
//!   was made, and passes it on.
//! - **`func_800A25D0` is called without its argument** by `func_800A2540` (the player is
//!   still in the register; category D) and `func_800A25DC` is a K&R definition that the
//!   dossier and the skeleton miss. The port passes the block.
//! - **`func_800A22C8`, `func_800A2018`, `func_800A2060`, `func_800A2058`,
//!   `func_800A2314`, `func_800A2534`** return nothing; the value of
//!   `func_800A22C8` (declared `int`, no `return`) is a leftover that no
//!   caller reads.
//! - **The player's tint colour `float` triple** at `+4` of the tint block is
//!   read by `func_800A1F0C` and written by `func_800A1F78`, `func_800A2060`;
//!   the player light query reads the colour it needs through
//!   `func_800A1F0C` only.
//! - **Rounding** of the tint to whole colour values adds 0.5 and truncates
//!   (`truncate_to_i32`); a stop of the console is a panic.
//! - **Heap.** The light set of the query is made and freed with the heap
//!   in the original; a zero word means no set.

use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec3::{IntVec3, Vec3, add_assign, dot, length, set, subtract};

use super::light_list::LightList;
use super::light_set::{DIRECTIONAL_LIGHT_DISTANCE, LightSet};
use crate::model::settings::{DrawSettings, LightingCallbacks};

/// The bytes of the floor-tint block (`func_800A1960`).
pub const FLOOR_TINT_SIZE: i32 = 0x10;

/// The bytes of the light-query block (`func_800A21C0`).
pub const LIGHT_QUERY_SIZE: i32 = 0x14;

/// How far the tint colour moves towards its target in one frame.
pub const TINT_STEP: f32 = 40.0;

/// How far the nearest light's colour moves towards its target in one frame.
pub const LIGHT_COLOR_STEP: i32 = 40;

/// The floor flag that switches the floor tint off.
const FLOOR_FLAG_NO_TINT: u32 = 0x20_0000;

/// The floor flag that makes the tint grey.
const FLOOR_FLAG_GREY: u32 = 0x400_0000;

/// The bit of the player's top state that lets the floor tint the player
/// (the mask the tint passes to `func_80091E80`).
const TINTED_STATE: i32 = 4;

/// The colour of the tint where the floor gives none.
const WHITE: Vec3 = Vec3 {
    x: 255.0,
    y: 255.0,
    z: 255.0,
};

/// The height above the floor at which the floor's colour has faded to
/// white; above it the floor is not sampled.
const FADE_HEIGHT: f32 = 1000.0;

/// The bottom of the colour range in [`TintMode::DIM_FLOOR`].
const DIM_FLOOR_AMBIENT: i32 = 50;

/// The bottom of the colour range on a floor of class 0.
const DARK_CLASS_AMBIENT: i32 = 200;

/// The bottom of the colour range on any other floor.
const FLOOR_AMBIENT: i32 = 250;

/// `1 / 765` as the build has it: the sum of three channels to one grey
/// channel of 0 to 1.
const GREY_SCALE: f32 = 0.0013071895;

/// `1 / 255` as the build has it: a channel to 0 to 1.
const CHANNEL_SCALE: f32 = 0.0039215684;

/// What the floor tint asks of the player and the world (the functions of
/// `core2/1E6F080.c` and the fade overlay).
///
/// The methods stand for functions of other modules, called in the
/// original's order. They have no `#[doc(alias)]`: their docs name the
/// originals.
pub trait FloorTintEnvironment {
    /// Whether all bits of the mask are set in the top of the player's
    /// state stack (the original's `func_80091E80`); the tint asks for 4.
    fn top_state_has(&mut self, mask: i32) -> bool;
    /// The player's position (the original's `func_8009C128`).
    fn position(&mut self) -> Vec3;
    /// The height of the floor under the player (the original's
    /// `func_80096364`).
    fn floor_height(&mut self) -> f32;
    /// The flags of the floor under the player (the original's
    /// `func_80096628`).
    fn floor_flags(&mut self) -> u32;
    /// The three vertices of the floor triangle (the original's
    /// `func_80096604`).
    fn floor_triangle(&mut self) -> [Vec3; 3];
    /// The colours of the three vertices, red, green, blue and alpha (the
    /// original's `func_800965E0`).
    fn floor_triangle_colors(&mut self) -> [[u8; 4]; 3];
    /// How far the player is above the floor (the original's
    /// `func_800962D4`).
    fn height_above_floor(&mut self) -> f32;
    /// The player's fade effect, if it has one (the original's
    /// `func_800965D4`).
    fn fade_object(&mut self) -> Option<FadeObject>;
    /// The actor of a fade effect (the original's `func_80106790`).
    fn fade_actor(&mut self, object: FadeObject) -> FadeActor;
    /// The tint of a fade effect's actor (the original's
    /// `_subaddiefade_entrypoint_9`).
    fn fade_tint(&mut self, actor: FadeActor) -> IntVec3;
    /// The class of the floor the player stands on, which sets the ambient
    /// floor level: 0 for the dark one (the original's `func_800F40EC`).
    fn floor_class(&mut self) -> i32;
    /// Whether the player has a floor triangle to sample (the original's
    /// `func_800965C8`).
    fn has_floor(&mut self) -> bool;
}

/// What the player's light query asks of the rest of the game.
pub trait PlayerLightingEnvironment {
    /// The number of the current map (the original's `func_800EA05C`).
    fn map_number(&mut self) -> i32;
    /// The offset from the player's position to the centre of the sphere
    /// that is searched for lights, and the radius of it (the original's
    /// `func_80092B8C`).
    fn light_search(&mut self) -> (Vec3, f32);
    /// The player's position (the original's `func_8009C128`).
    fn position(&mut self) -> Vec3;
}

/// The handle of a fade effect (the original's `Unk80132ED0` pointer).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FadeObject(pub u32);

/// The handle of the actor of a fade effect (the original's `Actor`
/// pointer).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FadeActor(pub u32);

/// The mode of the floor tint (a byte of the block; [`FloorTint::set_mode`]
/// stores the low byte of any number).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TintMode(pub u8);

impl TintMode {
    /// The tint moves towards white.
    pub const WHITE: TintMode = TintMode(0);
    /// The floor's colour, mapped to the range from 50 to 255 (the mode of
    /// the maps not in `D_80119260`).
    pub const DIM_FLOOR: TintMode = TintMode(1);
    /// The floor's colour, mapped to the range from 200 or 250 to 255 (the
    /// mode of the maps in `D_80119260`).
    pub const FLOOR: TintMode = TintMode(2);
    /// The colour is held.
    pub const HELD: TintMode = TintMode(3);
}

/// The floor tint of the player (`PlayerState + 0x108`).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FloorTint {
    /// The mode (`+0x00`).
    pub mode: TintMode,
    /// The mode before the last change (`+0x01`).
    pub previous_mode: TintMode,
    /// The smoothed colour (`+0x04`).
    pub color: Vec3,
}

/// The size of the floor-tint block (`func_800A1960`).
#[doc(alias = "func_800A1960")]
pub const fn floor_tint_size() -> i32 {
    FLOOR_TINT_SIZE
}

/// The size of the light-query block (`func_800A21C0`).
#[doc(alias = "func_800A21C0")]
pub const fn light_query_size() -> i32 {
    LIGHT_QUERY_SIZE
}

/// The colour of the floor triangle at the player's position, on the
/// ground plane: the colour along the edge from vertex 1 to vertex 2 where
/// the line from vertex 0 through the player meets it, then blended towards
/// vertex 0's colour by how near the player is to vertex 0 (a part of
/// `func_800A1968`).
fn interpolate_triangle_color(
    mut position: Vec3,
    mut vertices: [Vec3; 3],
    rgb: &[[i32; 3]; 3],
) -> Vec3 {
    for vertex in &mut vertices {
        vertex.y = 0.0;
    }
    position.y = 0.0;
    let mut to_v0 = Vec3::default();
    subtract(&mut to_v0, &position, &vertices[0]);
    to_v0.y = 0.0;
    let mut edge01 = Vec3::default();
    subtract(&mut edge01, &vertices[0], &vertices[1]);
    edge01.y = 0.0;
    let mut edge_perp = Vec3::default();
    subtract(&mut edge_perp, &vertices[2], &vertices[1]);
    edge_perp.y = 0.0;
    let swap = edge_perp.x;
    edge_perp.x = -edge_perp.z;
    edge_perp.z = swap;
    let mut denominator = dot(&to_v0, &edge_perp);
    if denominator == 0.0 {
        denominator = 0.1;
    }
    let along = -dot(&edge01, &edge_perp) / denominator;
    let mut hit = Vec3::default();
    set(
        &mut hit,
        vertices[0].x + to_v0.x * along,
        0.0,
        vertices[0].z + to_v0.z * along,
    );
    let mut offset = Vec3::default();
    subtract(&mut offset, &hit, &vertices[1]);
    let mut blend = length(&offset) / (length(&edge_perp) + 0.01);
    let mut color = Vec3 {
        x: rgb[1][0] as f32 + (rgb[2][0] - rgb[1][0]) as f32 * blend,
        y: rgb[1][1] as f32 + (rgb[2][1] - rgb[1][1]) as f32 * blend,
        z: rgb[1][2] as f32 + (rgb[2][2] - rgb[1][2]) as f32 * blend,
    };
    subtract(&mut offset, &hit, &vertices[0]);
    blend = 1.0 - length(&to_v0) / (length(&offset) + 0.01);
    color.x += (rgb[0][0] as f32 - color.x) * blend;
    color.y += (rgb[0][1] as f32 - color.y) * blend;
    color.z += (rgb[0][2] as f32 - color.z) * blend;
    color
}

impl FloorTint {
    /// The floor colour under the player, 0 to 255 per channel, from the
    /// floor triangle's vertex colours, the height above the floor, the
    /// fade effect and the floor flags (`func_800A1968`); white when the
    /// player is not tinted, too high above the floor or on a floor without
    /// a tint.
    ///
    /// The original writes the channels into its caller's array one by one,
    /// but the channels are clamped to 0 to 255 before the fade step's
    /// conversions, so no conversion stops halfway and the returned colour
    /// is what the array holds at the end.
    ///
    /// # Panics
    ///
    /// At the fade step's conversion of a channel that is not a number. The
    /// console stops earlier, at the invalid operation that made it (an
    /// interpolation that overflows on a floor triangle that is almost a
    /// line through the player).
    #[doc(alias = "func_800A1968")]
    pub fn sample_floor_color(&self, environment: &mut impl FloorTintEnvironment) -> Vec3 {
        if !environment.top_state_has(TINTED_STATE) {
            return WHITE;
        }
        let position = environment.position();
        if position.y - environment.floor_height() > FADE_HEIGHT {
            return WHITE;
        }
        let floor_flags = environment.floor_flags();
        if floor_flags & FLOOR_FLAG_NO_TINT != 0 {
            return WHITE;
        }
        let vertices = environment.floor_triangle();
        let rgb = environment
            .floor_triangle_colors()
            .map(|[r, g, b, _]| [i32::from(r), i32::from(g), i32::from(b)]);
        let mut color = if rgb[0] == rgb[1] && rgb[0] == rgb[2] {
            Vec3 {
                x: rgb[0][0] as f32,
                y: rgb[0][1] as f32,
                z: rgb[0][2] as f32,
            }
        } else {
            interpolate_triangle_color(position, vertices, &rgb)
        };
        let blend = environment.height_above_floor() / FADE_HEIGHT;
        color.x += (255.0 - color.x) * blend;
        color.y += (255.0 - color.y) * blend;
        color.z += (255.0 - color.z) * blend;
        for channel in [&mut color.x, &mut color.y, &mut color.z] {
            *channel = channel.clamp(0.0, 255.0);
        }
        if environment.top_state_has(TINTED_STATE)
            && let Some(object) = environment.fade_object()
        {
            let actor = environment.fade_actor(object);
            let fade = environment.fade_tint(actor);
            color.x = (truncate_to_i32(color.x).wrapping_mul(fade.x) >> 8) as f32;
            color.y = (truncate_to_i32(color.y).wrapping_mul(fade.y) >> 8) as f32;
            color.z = (truncate_to_i32(color.z).wrapping_mul(fade.z) >> 8) as f32;
        }
        let ambient = if self.mode == TintMode::DIM_FLOOR {
            DIM_FLOOR_AMBIENT
        } else if environment.floor_class() == 0 {
            DARK_CLASS_AMBIENT
        } else {
            FLOOR_AMBIENT
        };
        let span = 255.0 - ambient as f32;
        if floor_flags & FLOOR_FLAG_GREY != 0 {
            color.x = (color.x + color.y + color.z) * span * GREY_SCALE + ambient as f32;
            color.y = color.x;
            color.z = color.x;
        } else {
            color.x = color.x * span * CHANNEL_SCALE + ambient as f32;
            color.y = color.y * span * CHANNEL_SCALE + ambient as f32;
            color.z = color.z * span * CHANNEL_SCALE + ambient as f32;
        }
        color
    }

    /// The smoothed tint rounded to whole colour values (`func_800A1F0C`).
    ///
    /// # Panics
    ///
    /// At a float conversion where the console stops.
    #[doc(alias = "func_800A1F0C")]
    pub fn rounded_color(&self) -> IntVec3 {
        IntVec3 {
            x: truncate_to_i32(self.color.x + 0.5),
            y: truncate_to_i32(self.color.y + 0.5),
            z: truncate_to_i32(self.color.z + 0.5),
        }
    }

    /// Starts the tint white, in [`TintMode::DIM_FLOOR`], or in
    /// [`TintMode::FLOOR`] on the maps of the table `maps` (`D_80119260`,
    /// terminated by 0) (`func_800A1F78`).
    #[doc(alias = "func_800A1F78")]
    pub fn init(&mut self, environment: &mut impl PlayerLightingEnvironment, maps: &[i16]) {
        let map = environment.map_number();
        self.color = WHITE;
        let listed = maps
            .iter()
            .take_while(|&&entry| entry != 0)
            .any(|&entry| map == i32::from(entry));
        self.mode = if listed {
            TintMode::FLOOR
        } else {
            TintMode::DIM_FLOOR
        };
        self.previous_mode = self.mode;
    }

    /// Changes the mode and remembers the old one, or, for -1, returns to the
    /// remembered one ([`FloorTint::restore_mode`]). The mode is compared as
    /// a word and stored as a byte (`func_800A2018`).
    #[doc(alias = "func_800A2018")]
    pub fn set_mode(&mut self, mode: i32) {
        if mode == -1 {
            self.restore_mode();
        } else if mode != i32::from(self.mode.0) {
            self.previous_mode = self.mode;
            self.mode = TintMode(mode as u8);
        }
    }

    /// Returns to the mode before the last change (`func_800A2018` with
    /// -1).
    pub fn restore_mode(&mut self) {
        self.mode = self.previous_mode;
    }

    /// Empty. Called once per frame by the player update with the player
    /// (`func_800A2058`).
    #[doc(alias = "func_800A2058")]
    pub fn frame_hook(_player: i32) {}

    /// Moves the smoothed colour towards its target by 40 per channel: the
    /// target is white in [`TintMode::WHITE`], the held colour in
    /// [`TintMode::HELD`], and otherwise the floor colour if the player has
    /// a floor (`func_800A2060`).
    ///
    /// # Panics
    ///
    /// As [`FloorTint::sample_floor_color`].
    #[doc(alias = "func_800A2060")]
    pub fn update(&mut self, environment: &mut impl FloorTintEnvironment) {
        let target = match self.mode {
            TintMode::WHITE => WHITE,
            TintMode::HELD => self.color,
            _ if environment.has_floor() => self.sample_floor_color(environment),
            _ => self.color,
        };
        for (channel, goal) in [
            (&mut self.color.x, target.x),
            (&mut self.color.y, target.y),
            (&mut self.color.z, target.z),
        ] {
            if *channel < goal {
                *channel += TINT_STEP;
                if goal < *channel {
                    *channel = goal;
                }
            } else if goal < *channel {
                *channel -= TINT_STEP;
                if *channel < goal {
                    *channel = goal;
                }
            }
        }
    }
}

/// A row of the per-map table of the light query (`D_80119270`): the map, how
/// many lights it allows and whether the player is lit by them. The table
/// ends with a row for map -1, the default.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LightQueryMapRow {
    /// The map number, or -1 for the last row.
    pub map: i16,
    /// The limit of lights.
    pub limit: u8,
    /// Whether the map lights the player with them.
    pub enabled: bool,
}

/// The address of a light set's block, which the model renderer gets as a
/// callback argument. The port never follows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LightSetHandle(pub u32);

/// A light set with the address the model renderer knows it by.
#[derive(Debug, Clone, PartialEq)]
pub struct OwnedLightSet {
    /// The address of the block in the original.
    pub handle: LightSetHandle,
    /// The set.
    pub set: LightSet,
}

/// The player's light query (`PlayerState + 0xB4`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PlayerLightQuery {
    /// The most lights the query uses (`+0x00`, a signed byte).
    pub limit: i8,
    /// Whether the map lets the player be lit by the lights (`+0x01`).
    pub enabled: bool,
    /// Whether the query is active (`+0x02`). A byte: the readers test it
    /// against 0, and [`PlayerLightQuery::active_flag`] returns it as it is.
    pub active: u8,
    /// The once-per-frame guard (`+0x03`).
    pub updated: bool,
    /// The light set while the query is active (`+0x04`).
    pub light_set: Option<OwnedLightSet>,
    /// The smoothed colour of the nearest light (`+0x08`).
    pub color: IntVec3,
}

/// Scales each channel of `color` by `tint / 256` (`func_800A22C8`).
#[doc(alias = "func_800A22C8")]
pub fn scale_color_by_tint(color: &mut IntVec3, tint: &IntVec3) {
    color.x = color.x.wrapping_mul(tint.x) / 256;
    color.y = color.y.wrapping_mul(tint.y) / 256;
    color.z = color.z.wrapping_mul(tint.z) / 256;
}

impl PlayerLightQuery {
    /// Looks the current map up in `table` and sets the limit and the
    /// enable flag, then makes the light set to match (`func_800A21C8`).
    /// `block` is the address of the set's block if one is made.
    ///
    /// # Panics
    ///
    /// If the table has no row for map -1 and the map is not in it.
    #[doc(alias = "func_800A21C8")]
    pub fn configure_for_map(
        &mut self,
        environment: &mut impl PlayerLightingEnvironment,
        lights: &LightList,
        table: &[LightQueryMapRow],
        block: LightSetHandle,
    ) {
        let map = environment.map_number();
        let row = *table
            .iter()
            .find(|row| row.map == -1 || map == i32::from(row.map))
            .expect("the table ends with a row for map -1");
        self.limit = row.limit as i8;
        self.enabled = row.enabled;
        if row.map == -1 && lights.claimed_count() > 0 {
            self.limit = 2;
            self.enabled = false;
        }
        self.limit = self.limit.min(2);
        self.set_active(self.limit != 0, lights, block);
    }

    /// Switches the query off (`func_800A22A8`).
    #[doc(alias = "func_800A22A8")]
    pub fn disable(&mut self) {
        self.active = 0;
        if let Some(owned) = self.light_set.take() {
            owned.set.release();
        }
    }

    /// Sets the active flag and makes or frees the light set to match
    /// (`func_800A25DC`). `block` is the address of the new block if one is
    /// made.
    #[doc(alias = "func_800A25DC")]
    pub fn set_active(&mut self, enable: bool, lights: &LightList, block: LightSetHandle) {
        if !enable {
            self.disable();
            return;
        }
        self.active = 1;
        if self.light_set.is_none() {
            self.light_set = Some(OwnedLightSet {
                handle: block,
                set: LightSet::new(
                    usize::try_from(self.limit).expect("a light set has a capacity of 0 or more"),
                    lights,
                ),
            });
        }
    }

    /// Whether the query is active (`func_800A25D0`).
    #[doc(alias = "func_800A25D0")]
    pub fn active_flag(&self) -> u8 {
        self.active
    }

    /// Clears the once-per-frame guard (`func_800A2534`).
    #[doc(alias = "func_800A2534")]
    pub fn begin_frame(&mut self) {
        self.updated = false;
    }

    /// Sets the set's ambient colour to the map's ambient light times
    /// `tint` (`func_800A2314`).
    ///
    /// # Panics
    ///
    /// If the query has no light set (the original writes through NULL).
    #[doc(alias = "func_800A2314")]
    pub fn set_ambient(&mut self, lights: &LightList, tint: &IntVec3) {
        let mut ambient = lights.map_ambient_color();
        scale_color_by_tint(&mut ambient, tint);
        self.light_set
            .as_mut()
            .expect("the light query has a light set")
            .set
            .set_ambient(&ambient);
    }

    /// The once-per-frame update: gathers the lights around the player,
    /// adds the map's directional light tinted by the floor if there is
    /// room, and moves the nearest light's colour towards the stored one by
    /// 40 per channel (`func_800A235C`).
    ///
    /// # Panics
    ///
    /// If the query has no light set, and as [`LightSet::gather`].
    #[doc(alias = "func_800A235C")]
    pub fn update(
        &mut self,
        floor_tint: &FloorTint,
        environment: &mut impl PlayerLightingEnvironment,
        lights: &LightList,
    ) {
        let tint = floor_tint.rounded_color();
        self.set_ambient(lights, &tint);
        let (mut center, range) = environment.light_search();
        let position = environment.position();
        add_assign(&mut center, &position);
        let limit = self.limit;
        let enabled = self.enabled;
        let set = &mut self
            .light_set
            .as_mut()
            .expect("the light query has a light set")
            .set;
        let mut light_count = set.gather(lights, &center, range);
        if usize::try_from(limit).is_ok_and(|limit| light_count < limit) && enabled {
            let light = lights.directional_light();
            let mut color = light.color;
            let direction = light.direction;
            scale_color_by_tint(&mut color, &tint);
            let distance = if light_count != 0 {
                set.entries()[0].distance
            } else {
                DIRECTIONAL_LIGHT_DISTANCE
            };
            light_count += usize::from(set.push(&direction, &color, distance));
        }
        if light_count != 0 {
            let first = &mut set.entries_mut()[0];
            let target = first.color;
            first.color = self.color;
            let goals = [target.x, target.y, target.z];
            for (channel, goal) in [&mut first.color.x, &mut first.color.y, &mut first.color.z]
                .into_iter()
                .zip(goals)
            {
                if *channel < goal {
                    *channel = channel.wrapping_add(LIGHT_COLOR_STEP);
                    if goal < *channel {
                        *channel = goal;
                    }
                } else if goal < *channel {
                    *channel = channel.wrapping_sub(LIGHT_COLOR_STEP);
                    if *channel < goal {
                        *channel = goal;
                    }
                }
            }
            self.color = first.color;
        }
    }

    /// Sets the model renderer up to draw the player: with the floor tint
    /// as a flat colour when the query is not active, otherwise with the
    /// player's light set, after the once-per-frame update (`func_800A2540`).
    /// `alpha` is the draw's fade alpha.
    ///
    /// # Panics
    ///
    /// As [`PlayerLightQuery::update`].
    #[doc(alias = "func_800A2540")]
    pub fn prepare_draw(
        &mut self,
        floor_tint: &FloorTint,
        environment: &mut impl PlayerLightingEnvironment,
        lights: &LightList,
        settings: &mut DrawSettings,
        alpha: i32,
    ) {
        if self.active == 0 {
            let tint = floor_tint.rounded_color();
            settings.set_env_color(tint.x as u32, tint.y as u32, tint.z as u32, alpha);
            return;
        }
        if !self.updated {
            self.update(floor_tint, environment, lights);
            self.updated = true;
        }
        let block = self.light_set.as_ref().map_or(0, |owned| owned.handle.0);
        settings.set_lighting_callbacks(LightingCallbacks::Lit, 0, block as i32, alpha);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct White;

    impl FloorTintEnvironment for White {
        fn top_state_has(&mut self, _mask: i32) -> bool {
            false
        }
        fn position(&mut self) -> Vec3 {
            Vec3::default()
        }
        fn floor_height(&mut self) -> f32 {
            0.0
        }
        fn floor_flags(&mut self) -> u32 {
            0
        }
        fn floor_triangle(&mut self) -> [Vec3; 3] {
            [Vec3::default(); 3]
        }
        fn floor_triangle_colors(&mut self) -> [[u8; 4]; 3] {
            [[0; 4]; 3]
        }
        fn height_above_floor(&mut self) -> f32 {
            0.0
        }
        fn fade_object(&mut self) -> Option<FadeObject> {
            None
        }
        fn fade_actor(&mut self, _object: FadeObject) -> FadeActor {
            FadeActor(0)
        }
        fn fade_tint(&mut self, _actor: FadeActor) -> IntVec3 {
            IntVec3::default()
        }
        fn floor_class(&mut self) -> i32 {
            0
        }
        fn has_floor(&mut self) -> bool {
            false
        }
    }

    #[test]
    fn the_mode_changes_and_returns() {
        let mut tint = FloorTint {
            mode: TintMode::DIM_FLOOR,
            ..FloorTint::default()
        };
        tint.set_mode(2);
        assert_eq!(
            (tint.mode, tint.previous_mode),
            (TintMode::FLOOR, TintMode::DIM_FLOOR)
        );
        tint.set_mode(2);
        assert_eq!(
            (tint.mode, tint.previous_mode),
            (TintMode::FLOOR, TintMode::DIM_FLOOR)
        );
        tint.set_mode(-1);
        assert_eq!(tint.mode, TintMode::DIM_FLOOR);
    }

    #[test]
    fn the_tint_moves_towards_white_by_forty_and_stops_there() {
        let mut tint = FloorTint {
            mode: TintMode::DIM_FLOOR,
            previous_mode: TintMode::DIM_FLOOR,
            color: Vec3 {
                x: 100.0,
                y: 230.0,
                z: 255.0,
            },
        };
        // Mode 1 without a floor holds the colour.
        tint.update(&mut White);
        assert_eq!(
            tint.color,
            Vec3 {
                x: 100.0,
                y: 230.0,
                z: 255.0
            }
        );
        tint.mode = TintMode::WHITE;
        tint.update(&mut White);
        assert_eq!(
            tint.color,
            Vec3 {
                x: 140.0,
                y: 255.0,
                z: 255.0
            }
        );
    }

    #[test]
    fn a_colour_is_scaled_by_a_tint_over_256() {
        let mut color = IntVec3 {
            x: 255,
            y: 100,
            z: -100,
        };
        scale_color_by_tint(
            &mut color,
            &IntVec3 {
                x: 128,
                y: 256,
                z: 64,
            },
        );
        assert_eq!(
            color,
            IntVec3 {
                x: 127,
                y: 100,
                z: -25
            }
        );
    }

    #[test]
    fn the_set_is_made_and_freed_with_the_active_flag() {
        let lights = LightList::new();
        let mut query = PlayerLightQuery {
            limit: 2,
            ..PlayerLightQuery::default()
        };
        query.set_active(true, &lights, LightSetHandle(0x8090_0000));
        assert_eq!(query.active_flag(), 1);
        assert_eq!(
            query.light_set.as_ref().map(|s| s.handle),
            Some(LightSetHandle(0x8090_0000))
        );
        query.set_active(true, &lights, LightSetHandle(0x8090_1000));
        assert_eq!(
            query.light_set.as_ref().map(|s| s.handle),
            Some(LightSetHandle(0x8090_0000))
        );
        query.disable();
        assert_eq!(query.active_flag(), 0);
        assert!(query.light_set.is_none());
    }

    #[test]
    fn the_map_table_is_searched_to_its_last_row() {
        struct Map(i32);
        impl PlayerLightingEnvironment for Map {
            fn map_number(&mut self) -> i32 {
                self.0
            }
            fn light_search(&mut self) -> (Vec3, f32) {
                (Vec3::default(), 0.0)
            }
            fn position(&mut self) -> Vec3 {
                Vec3::default()
            }
        }
        let table = [
            LightQueryMapRow {
                map: 7,
                limit: 1,
                enabled: true,
            },
            LightQueryMapRow {
                map: -1,
                limit: 2,
                enabled: true,
            },
        ];
        let lights = LightList::new();
        let mut query = PlayerLightQuery::default();
        query.configure_for_map(&mut Map(7), &lights, &table, LightSetHandle(1));
        assert_eq!((query.limit, query.enabled, query.active), (1, true, 1));
        query.configure_for_map(&mut Map(8), &lights, &table, LightSetHandle(1));
        assert_eq!((query.limit, query.enabled), (2, true));
    }

    #[test]
    fn a_limit_of_three_or_more_is_two() {
        struct Map(i32);
        impl PlayerLightingEnvironment for Map {
            fn map_number(&mut self) -> i32 {
                self.0
            }
            fn light_search(&mut self) -> (Vec3, f32) {
                (Vec3::default(), 0.0)
            }
            fn position(&mut self) -> Vec3 {
                Vec3::default()
            }
        }
        let table = [
            LightQueryMapRow {
                map: 3,
                limit: 3,
                enabled: true,
            },
            LightQueryMapRow {
                map: 4,
                limit: 4,
                enabled: false,
            },
            LightQueryMapRow {
                map: -1,
                limit: 2,
                enabled: true,
            },
        ];
        let lights = LightList::new();
        for map in [3, 4] {
            let mut query = PlayerLightQuery::default();
            query.configure_for_map(&mut Map(map), &lights, &table, LightSetHandle(1));
            assert_eq!(query.limit, 2);
            assert_eq!(query.light_set.as_ref().map(|s| s.set.capacity()), Some(2));
        }
    }
}
