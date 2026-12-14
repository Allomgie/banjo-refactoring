//! `world::scene::lens_flare` (TU `overlays/ch/lensflare.c`, five functions): the sun's lens flare, one actor kind
//! of the scene that the auto-spawn places on every map of its table.
//!
//! | Original | Rust |
//! |---|---|
//! | `chlensflare_entrypoint_0` | [`map_has_lens_flare`] (with [`FlareTable::index_of`]) |
//! | `chlensflare_entrypoint_1` | [`lens_flare_info`] (the descriptor) |
//! | `func_80800084_chlensflare` | [`flare_first_update`] |
//! | `func_808000FC_chlensflare` | [`flare_draw`] (with `flare_fade` and `draw_flare_elements`) |
//! | `func_80800634_chlensflare` | [`flare_on_message`] |
//!
//! The flare asks whether the map has a flare (the map is in the table and has a sky); its first update finds the
//! map's row or marks the actor for deletion, and starts hidden; message 0x95 registers an occlusion probe; the
//! draw moves the probe to the sun's point (point 4 of sky layer 0), eases the fade towards the sun's squared
//! distance from the screen's centre while the probe sees the sun (or while the actor's bit 20 is set), and while the
//! flare shows draws the map's glare tint and the flare's elements along the line from the sun through the centre.
//!
//! # Decisions
//!
//! * **Services.** The kind asks the rest of the game through [`FlareServices`], one method per original callee that
//!   the oracle replaces by a stub (the family pattern of the sibling kinds); [`FlareWorld`] bundles it with the
//!   actor world and the scene's state. bt_core's vector maths and `mlAbsF` run for real. The sky check of the
//!   query (`_gcskyDll_entrypoint_3`) is the service [`FlareServices::sky_present`]: the world binds it to
//!   `world::scene::sky::map_has_sky`.
//! * **The table** is the leaf's state [`FlareTable`], a field of [`Scene`](super::Scene) and ROM content
//!   (`D_808008F0_chlensflare`, seven rows of a map and an element list, the last row the terminator). It is built
//!   by [`FlareTable::from_rows`] from the symbols' words at run time; no value of it is in this file. The
//!   terminator row is dropped; the glare row (the element of kind 0) is the last element of each list.
//! * **The kind's block** is [`FlareLocal`] (the row's index at +0x24 and the fade at +0x34 of the actor); the other
//!   bytes of the block are not read. The probe handle is the byte at +0x50 of the actor (the high byte of the
//!   stage-F word `target_pitch`, a big-endian word) and the latch is bit 20 of the lifecycle word (+0x64); both are
//!   private views here (Q-4dL7-41).
//! * **The descriptor** names the hooks this unit ports (the draw, the first update and the message hook); the
//!   alternative update (`func_80105834`), the spawn (`func_80107C2C`) and the data words are initialised data of
//!   the build and the framework's (the sibling kinds' form).
//!
//! # Panics
//!
//! * A flare whose row index names no row of the table (the original reads past the table): "lens flare: the row {n}
//!   is not in the table" (the first update always stores a valid one).
//! * A table without a terminator row, or an element list without a glare row, at the load.

use super::SceneState;
use crate::actors::framework::array::{Actor, ActorIndex};
use crate::actors::framework::kind::ActorInfo;
use crate::actors::framework::messages::Message;
use crate::actors::framework::world::{ActorWorld, AssetRef};
use crate::world::manager::MapId;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::abs_f32;
use bt_core::math::vec3::{
    Vec3, add, add_assign_scaled, copy, length_squared, set, set_length_into, subtract,
};
use bt_render::gfx::display_list::DisplayList;

/// The two coordinates of the screen's centre, the fade's distance is measured from (the original's 152 and 114).
const SCREEN_CENTRE: [f32; 2] = [152.0, 114.0];
/// The screen's size that mirrors the probe's position before it is unprojected (304 and 228).
const SCREEN_SIZE: [f32; 2] = [304.0, 228.0];
/// The divisor that turns the squared distance into the fade's target.
const FADE_SCALE: f32 = 19602.0;
/// The factor the fade eases by per frame.
const FADE_RATE: f32 = 1.35;
/// The fade a flare starts with and takes when it is hidden: above one, nothing is drawn.
const HIDDEN: f32 = 1.01;
/// The squared distance from the camera beyond which an element is pulled in to [`FAR`].
const FAR_SQUARED: f32 = 400_000_000.0;
/// The distance an element beyond [`FAR_SQUARED`] is placed at.
const FAR: f32 = 20_000.0;
/// The sprite asset of the flare's elements.
pub const FLARE_SPRITE: i32 = 0x9D2;
/// The message that registers the occlusion probe.
pub const PROBE_MESSAGE: Message = Message(0x95);
/// The layer and the point of the sky model that is the sun.
const SUN_LAYER: i32 = 0;
const SUN_POINT: i32 = 4;
/// The lifecycle bit the flare uses as its latch (bit 20 of the word at +0x64): while it is set the flare shows
/// although the probe does not see the sun; the draw clears it.
const LATCH: u32 = 1 << 20;
/// The byte offset of the probe handle in the stage-F word `target_pitch` (+0x50, big endian: the high byte).
const PROBE_SHIFT: u32 = 24;
/// The offset of the row's index in the actor's block (+0x24, word 3 of the block at +0x18).
const INDEX_WORD: usize = 3;
/// The offset of the fade in the actor's block (+0x34, word 7).
const FADE_WORD: usize = 7;

/// One element of a flare: a tint colour, a size and a place on the line through the screen's centre (16 bytes in
/// the ROM).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FlareElement {
    /// The element's colour (red, green, blue).
    pub colour: [u8; 3],
    /// The element's opacity.
    pub alpha: u8,
    /// The size (+4), before the fade is added.
    pub scale: f32,
    /// The place on the line from the sun towards the centre (+8), in units of the axis.
    pub offset: f32,
    /// How it is drawn (+0xC): 1 and 2 the sprite's frame 0 with a roll of 0 and 45 degrees, 3 its frame 1 with the
    /// roll of the last one; 0 is the glare row, which ends the list and gives the map's tint.
    pub kind: u8,
}

impl FlareElement {
    /// The size of an element in the ROM.
    pub const SIZE: usize = 16;

    /// The element of 16 bytes (big endian).
    ///
    /// # Panics
    ///
    /// If `bytes` is shorter than [`FlareElement::SIZE`].
    pub fn from_bytes(bytes: &[u8]) -> Self {
        let word =
            |at: usize| f32::from_be_bytes(bytes[at..at + 4].try_into().expect("four bytes"));
        FlareElement {
            colour: [bytes[0], bytes[1], bytes[2]],
            alpha: bytes[3],
            scale: word(4),
            offset: word(8),
            kind: bytes[0xC],
        }
    }

    /// The elements of a list of bytes, up to and including the glare row (the first element of kind 0).
    ///
    /// # Panics
    ///
    /// "lens flare: an element list without a glare row" where no element has kind 0.
    pub fn list_from_bytes(bytes: &[u8]) -> Vec<FlareElement> {
        let mut list = Vec::new();
        for chunk in bytes.chunks_exact(Self::SIZE) {
            let element = FlareElement::from_bytes(chunk);
            list.push(element);
            if element.kind == 0 {
                return list;
            }
        }
        panic!("lens flare: an element list without a glare row");
    }
}

/// One map of the table: its id and its flare's elements, the glare row last.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FlareMap {
    /// The map's id (the table's first word of the row).
    pub map: i32,
    /// The map's elements (the list the row's second word names), ending with the glare row.
    pub elements: Vec<FlareElement>,
}

/// The lens flare's table of maps (`D_808008F0_chlensflare`, ROM content), a field of the scene; the terminator row
/// is dropped.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FlareTable {
    /// The maps, in the table's order.
    pub maps: Vec<FlareMap>,
}

impl FlareTable {
    /// The table from the ROM's rows: a map id and the address of its element list; `elements_at` gives the list at
    /// an address. The first row with the map −1 ends the table and is dropped.
    ///
    /// # Panics
    ///
    /// "lens flare: the table has no terminator row" where no row has the map −1.
    pub fn from_rows(
        rows: &[(i32, u32)],
        mut elements_at: impl FnMut(u32) -> Vec<FlareElement>,
    ) -> Self {
        let mut maps = Vec::new();
        for &(map, list) in rows {
            if map == -1 {
                return FlareTable { maps };
            }
            maps.push(FlareMap {
                map,
                elements: elements_at(list),
            });
        }
        panic!("lens flare: the table has no terminator row");
    }

    /// The index of the map's row (the first match), if the map has one.
    pub fn index_of(&self, map: MapId) -> Option<usize> {
        self.maps.iter().position(|row| i32::from(map.0) == row.map)
    }
}

/// The kind's block of an actor: the row of the current map and the fade.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FlareLocal {
    /// The index of the map's row in the table (+0x24).
    pub index: i32,
    /// The fade (+0x34): at most 1 while the flare shows, `HIDDEN` while it is hidden.
    pub fade: f32,
}

impl FlareLocal {
    /// Reads the block of an actor.
    pub fn of(actor: &Actor) -> Self {
        let word = |n: usize| -> [u8; 4] {
            actor.local[4 * n..4 * n + 4]
                .try_into()
                .expect("four bytes")
        };
        FlareLocal {
            index: i32::from_be_bytes(word(INDEX_WORD)),
            fade: f32::from_be_bytes(word(FADE_WORD)),
        }
    }

    /// Stores the block into an actor (the bytes beside the two words stay).
    pub fn store(&self, actor: &mut Actor) {
        actor.local[4 * INDEX_WORD..4 * INDEX_WORD + 4].copy_from_slice(&self.index.to_be_bytes());
        actor.local[4 * FADE_WORD..4 * FADE_WORD + 4].copy_from_slice(&self.fade.to_be_bytes());
    }
}

/// What the flare asks of the rest of the game, one method per original callee that the oracle replaces by a stub
/// (R-reach). The graphics list the draw works on is the hook's.
pub trait FlareServices {
    /// `func_800EA05C`: the map the world is in.
    fn current_map(&mut self) -> MapId;
    /// `_gcskyDll_entrypoint_3`: whether the current map has a sky (`world::scene::sky::map_has_sky`).
    fn sky_present(&mut self) -> bool;
    /// `func_800FFAB0`: marks an actor for deletion.
    fn mark_for_deletion(&mut self, actor: ActorIndex);
    /// `func_800E8714(0)`: registers an occlusion probe and gives its handle (the original's argument is the
    /// literal 0, the probe's mode).
    fn register_probe(&mut self) -> u8;
    /// `func_800BFFB4`: a point of a sky layer's model, in the world; `None` where the layer has none.
    fn sky_point(&mut self, layer: i32, point: i32) -> Option<Vec3>;
    /// `func_800E8830`: moves a probe.
    fn set_probe_position(&mut self, probe: u8, position: &Vec3);
    /// `func_800E88AC`: the probe's visibility on the current screen: the original's return value (1 for visible)
    /// and the sample's screen position.
    fn probe_screen(&mut self, probe: u8) -> (i32, [f32; 2]);
    /// `func_800E40DC`: the point of the world behind a screen position (the first of its two outputs; the second,
    /// the view's rotation, the flare overwrites before it reads it).
    fn unproject(&mut self, x: f32, y: f32) -> Vec3;
    /// `func_800E3980`: the camera's position.
    fn camera_position(&mut self) -> Vec3;
    /// `func_800B99CC`: tints the screen's scissor by a colour with an opacity.
    fn draw_screen_tint(&mut self, gfx: &mut DisplayList, alpha: i32, colour: [i32; 3]);
    /// `func_800E2588`: the sprites' combine mode.
    fn set_sprite_combine_mode(&mut self, mode: i32);
    /// `func_800E24F8`: the sprites' colour.
    fn set_sprite_colour(&mut self, red: i32, green: i32, blue: i32);
    /// `func_800D674C`: the asset of an id (loaded on a miss).
    fn cached_asset(&mut self, id: i32) -> AssetRef;
    /// `func_800E2594`: opens a batch of draws of a sprite asset.
    fn begin_sprites(&mut self, gfx: &mut DisplayList, sprite: AssetRef);
    /// `func_800E2530`: the sprites' roll, in degrees.
    fn set_sprite_roll(&mut self, roll: f32);
    /// `func_800E2720`: draws a frame of the batch's sprite as a billboard (the original's third argument is the
    /// literal 0).
    fn draw_sprite(
        &mut self,
        gfx: &mut DisplayList,
        frame: i32,
        position: &Vec3,
        scale: &Vec3,
        alpha: i32,
    );
    /// `func_800E2A14`: closes the batch.
    fn end_sprites(&mut self, gfx: &mut DisplayList);
}

/// What the flare's functions need of the world.
pub trait FlareWorld: ActorWorld + SceneState + FlareServices {}

impl<W> FlareWorld for W where W: ActorWorld + SceneState + FlareServices {}

/// The flare's block of an actor.
fn local_of<W: FlareWorld>(world: &W, actor: ActorIndex) -> FlareLocal {
    FlareLocal::of(world.actors().get(actor))
}

/// Stores the flare's block.
fn set_local<W: FlareWorld>(world: &mut W, actor: ActorIndex, local: &FlareLocal) {
    local.store(world.actors_mut().get_mut(actor));
}

/// The actor's probe handle: the byte at +0x50.
fn probe_of(actor: &Actor) -> u8 {
    (actor.target_pitch.to_bits() >> PROBE_SHIFT) as u8
}

/// Stores the probe handle into the byte at +0x50 (the other bytes of the word stay).
fn set_probe(actor: &mut Actor, probe: u8) {
    let bits =
        (actor.target_pitch.to_bits() & !(0xFF << PROBE_SHIFT)) | (u32::from(probe) << PROBE_SHIFT);
    actor.target_pitch = f32::from_bits(bits);
}

/// F1. Whether the current map has a flare: the map has a sky and a row of the table. The map is asked first, then
/// the sky.
#[doc(alias = "chlensflare_entrypoint_0")]
#[doc(alias = "_chlensflare_entrypoint_0")]
pub fn map_has_lens_flare<W: SceneState + FlareServices>(world: &mut W) -> bool {
    let map = world.current_map();
    if !world.sky_present() {
        return false;
    }
    world.scene().flare_table.index_of(map).is_some()
}

/// F2. The flare's descriptor: the draw, the first update and the message hook (the descriptor's other words are
/// the framework's and the build's).
#[doc(alias = "chlensflare_entrypoint_1")]
#[doc(alias = "_chlensflare_entrypoint_1")]
pub fn lens_flare_info<W: FlareWorld>() -> ActorInfo<W> {
    ActorInfo {
        draw: Some(flare_draw::<W>),
        first_update: Some(flare_first_update::<W>),
        on_message: Some(flare_on_message::<W>),
        ..ActorInfo::default()
    }
}

/// F3. The first update: finds the current map's row and stores its index, with the fade hidden; a map without a
/// row marks the actor for deletion and writes nothing.
#[doc(alias = "func_80800084_chlensflare")]
pub fn flare_first_update<W: FlareWorld>(world: &mut W, actor: ActorIndex) {
    let map = world.current_map();
    match world.scene().flare_table.index_of(map) {
        None => world.mark_for_deletion(actor),
        Some(index) => {
            let local = FlareLocal {
                index: index as i32,
                fade: HIDDEN,
            };
            set_local(world, actor, &local);
        }
    }
}

/// F4a. The first part of the draw: the sun's point, the probe, and the fade. Returns the fade (at most 1), the sun
/// and the sample's screen position where the flare shows; `None` where the draw stops (no sun point, hidden, or
/// faded out), after storing the fade as the original does.
fn flare_fade<W: FlareWorld>(world: &mut W, actor: ActorIndex) -> Option<(f32, Vec3, [f32; 2])> {
    let sun = world.sky_point(SUN_LAYER, SUN_POINT)?;
    let probe = probe_of(world.actors().get(actor));
    world.set_probe_position(probe, &sun);
    let (seen, screen) = world.probe_screen(probe);
    let mut local = local_of(world, actor);
    let latched = world.actors().get(actor).lifecycle.0 & LATCH != 0;
    let fade;
    if seen == 1 || latched {
        let dx = abs_f32(screen[0] - SCREEN_CENTRE[0]);
        let dy = abs_f32(screen[1] - SCREEN_CENTRE[1]);
        let target = (dx * dx + dy * dy) / FADE_SCALE;
        if local.fade < target {
            local.fade *= FADE_RATE;
            if target < local.fade {
                local.fade = target;
            }
        } else {
            local.fade /= FADE_RATE;
            if local.fade < target {
                local.fade = target;
            }
        }
        fade = local.fade;
    } else {
        if local.fade < HIDDEN {
            local.fade *= FADE_RATE;
        }
        if 1.0 < local.fade {
            local.fade = HIDDEN;
            set_local(world, actor, &local);
            return None;
        }
        fade = local.fade;
    }
    set_local(world, actor, &local);
    if 1.0 < fade {
        return None;
    }
    Some((fade, sun, screen))
}

/// The opacity of an element at a fade: its alpha times the fade's remainder, truncated.
fn faded_alpha(alpha: u8, fade: f32) -> i32 {
    truncate_to_i32(f32::from(alpha) * (1.0 - fade))
}

/// F4b. The elements: each is drawn at its place on the axis (pulled in where it is beyond [`FAR_SQUARED`] of the
/// camera), with the colour, the size plus the fade and the kind's frame and roll. An element whose alpha equals the
/// one before gets one more.
fn draw_flare_elements<W: FlareWorld>(
    world: &mut W,
    gfx: &mut DisplayList,
    elements: &[FlareElement],
    fade: f32,
    sun: &Vec3,
    axis: &Vec3,
) {
    let mut previous = 0;
    for element in elements.iter().take_while(|element| element.kind != 0) {
        let mut alpha = faded_alpha(element.alpha, fade);
        if alpha == previous {
            alpha += 1;
        }
        previous = alpha;
        let [red, green, blue] = element.colour.map(i32::from);
        world.set_sprite_colour(red, green, blue);
        let mut scale = Vec3::new(0.0, 0.0, 0.0);
        let size = element.scale + fade;
        set(&mut scale, size, size, size);
        let mut position = Vec3::new(0.0, 0.0, 0.0);
        copy(&mut position, sun);
        add_assign_scaled(&mut position, axis, element.offset);
        let camera = world.camera_position();
        let mut from_camera = Vec3::new(0.0, 0.0, 0.0);
        subtract(&mut from_camera, &position, &camera);
        if FAR_SQUARED < length_squared(&from_camera) {
            let long = from_camera;
            set_length_into(&mut from_camera, &long, FAR);
            add(&mut position, &camera, &from_camera);
        }
        match element.kind {
            1 => {
                world.set_sprite_roll(0.0);
                world.draw_sprite(gfx, 0, &position, &scale, alpha);
            }
            2 => {
                world.set_sprite_roll(45.0);
                world.draw_sprite(gfx, 0, &position, &scale, alpha);
            }
            3 => world.draw_sprite(gfx, 1, &position, &scale, alpha),
            _ => {}
        }
    }
}

/// F4. The draw: while the flare shows (see `flare_fade`) the map's glare tint (where its colour is not zero) and
/// the elements, in one batch of the flare's sprite; the latch is cleared at the end of a full draw.
///
/// # Panics
///
/// "lens flare: the row {n} is not in the table" where the actor's index names no row.
#[doc(alias = "func_808000FC_chlensflare")]
pub fn flare_draw<W: FlareWorld>(world: &mut W, actor: ActorIndex, gfx: &mut DisplayList) {
    let Some((fade, sun, screen)) = flare_fade(world, actor) else {
        return;
    };
    let mirrored = [SCREEN_SIZE[0] - screen[0], SCREEN_SIZE[1] - screen[1]];
    let point = world.unproject(mirrored[0], mirrored[1]);
    let mut axis = Vec3::new(0.0, 0.0, 0.0);
    subtract(&mut axis, &point, &sun);
    let index = local_of(world, actor).index;
    let elements = usize::try_from(index)
        .ok()
        .and_then(|row| world.scene().flare_table.maps.get(row))
        .unwrap_or_else(|| panic!("lens flare: the row {index} is not in the table"))
        .elements
        .clone();
    let glare = elements.iter().find(|element| element.kind == 0).copied();
    if let Some(glare) = glare.filter(|glare| glare.colour[0] != 0) {
        let colour = glare.colour.map(i32::from);
        world.draw_screen_tint(gfx, faded_alpha(glare.alpha, fade), colour);
    }
    world.set_sprite_combine_mode(0);
    if let Some(first) = elements.first() {
        let [red, green, blue] = first.colour.map(i32::from);
        world.set_sprite_colour(red, green, blue);
    }
    let sprite = world.cached_asset(FLARE_SPRITE);
    world.begin_sprites(gfx, sprite);
    draw_flare_elements(world, gfx, &elements, fade, &sun, &axis);
    world.end_sprites(gfx);
    world.actors_mut().get_mut(actor).lifecycle.0 &= !LATCH;
}

/// F5. The message hook: message 0x95 registers the occlusion probe and keeps its handle (reply 1); any other
/// message is not handled (reply 0).
#[doc(alias = "func_80800634_chlensflare")]
pub fn flare_on_message<W: FlareWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    if message == PROBE_MESSAGE {
        let probe = world.register_probe();
        set_probe(world.actors_mut().get_mut(actor), probe);
        1
    } else {
        0
    }
}

#[cfg(test)]
mod tests;
