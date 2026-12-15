//! `world::mesh_fx::registry` (TUs `id/world.c` and `id/worldmake.c`; wave 4d, unit `l6/registry`): the map's mesh effects.
//!
//! The registry keeps one entry per mesh group of a map layer whose id lies in a range of a kind. It is made when a layer is
//! loaded, updated every frame while an entry is enabled and released with its owner or with the map. The kind of an entry
//! decides which leaf's init, update and release run on the entry's data; four typed getters give wave 5 the entry of a kind by
//! mesh id. The functions come in two overlays: the lookups and the frame update (`idworld`) and the creation, removal and
//! switching (`idworldmake`).
//!
//! | Original | Rust |
//! |---|---|
//! | `func_80800000_idworld` | [`MapMeshEffects::find`] |
//! | `idworld_entrypoint_0` to `_3` | [`MapMeshEffects::find_glow_alpha`], [`MapMeshEffects::find_flash_alpha`], [`MapMeshEffects::find_twinkle`], [`MapMeshEffects::find_controller`] |
//! | `idworld_entrypoint_4` | [`MapMeshEffects::find_wibble`] |
//! | `idworld_entrypoint_5` | [`update_map_mesh_effects`] |
//! | `func_80800000_idworldmake` | the private `make_entry` |
//! | `idworldmake_entrypoint_0`, `_1` | [`create_mesh_effects`], [`create_mesh_effect_as`] with [`MapMeshEffectKind::of_mesh_id`], [`MapMeshEffectKind::of_range_id`] |
//! | `idworldmake_entrypoint_2`, `_3`, `_4` | [`remove_mesh_effects`], [`free_map_mesh_effects`], [`init_map_mesh_effects`] |
//! | `idworldmake_entrypoint_5`, `_6`, `_7` | [`MapMeshEffects::set_enabled`], [`MapMeshEffects::set_enabled_except`], [`MapMeshEffects::set_mesh_enabled`] |
//!
//! Original globals: `D_80127EF8` (the vector of entries) is [`MeshFx::map_effects`](super::MeshFx::map_effects), a
//! [`MapMeshEffects`]; the two tables of function pointers (`D_80800AB0_idworldmake`: init and release per kind,
//! `D_808002C0_idworld`: update per kind) are the three hooks of [`RegistryWorld`].
//!
//! # Equivalence decisions
//!
//! - **The kind of an entry never changes** (O3): [`MapEffectData`] has one variant per kind, made by [`MapEffectData::new`]
//!   when the entry is made, and the kind byte of the original is the variant. The original's 0xA0 bytes behind the header are
//!   the variant's data; the leaves' own units fill the types in (those of the leaves not on main are provisional here, below).
//! - **The hooks are one seam.** The kinds' init, update and release hooks are functions of the resident code (the
//!   controller and the wave) and of eleven loader stubs of the leaves' overlays; none of the leaves is on main. [`RegistryWorld`]
//!   has one method for each of the three tables, and the concrete world dispatches on the variant of the data (the controller
//!   and the wave to [`MeshFxWorld`](super::MeshFxWorld)'s `init_controller` and its siblings, the others to their leaves'
//!   functions). The registry takes an entry's data out of the entry for the call (`std::mem::replace` with a fresh
//!   [`MapEffectData`] of its kind) and stores it back, so that no `&mut` of the registry is held across a world call.
//! - **The vector** is a `Vec`: its growth (a new block and the old one freed, five more entries each time) and the heap
//!   handle are not ported (D-20); `vector_erase` is [`Vec::remove`] (ordered).
//! - **The mesh ids of an owner's groups** come from [`RegistryWorld::map_effect_mesh_ids`], the original's
//!   `_glidmake_entrypoint_1` (the list with a skip count per id is the lower crate's); the registry makes its entries in the
//!   list's order.
//! - **The frame update is one pass in registry order** (Q-4dL6-5, answered (a)): a flash before its flash alpha reads the
//!   previous frame's level, one after it the current one.
//! - **`enabled`** is the low byte of the `int` the setters get (O1), stored as it comes and tested for non-zero.
//!
//! # Not ported by this unit
//!
//! The plan's F13 to F15 are no original function: the actor table's three dispatchers (F13), the kernels `LeafKernel` and
//! `MeshVisitor` with their callback (T8, T9, F14) and the four `ModelRenderWorld` methods that run them (Q-4dL6-3) name types
//! of the leaves' units (the twinkle's centre search, the furnace's kernels, the bounce's state), which are not on main. They
//! belong with the first leaf unit that needs them. The root declared [`MeshEffectHost`]; this module only gives it the
//! constants of the callers' literals, and its `is_map_layer` test is the wibble's (a function of the wibble's unit).
//!
//! # Glitch candidates (DEVIATIONS §1)
//!
//! - `idworld_entrypoint_5` and `idworldmake_entrypoint_2`, `_5`, `_6`, `_7` read the registry's vector without a test: without
//!   entries (before the first create, after `free_map_mesh_effects`) the original reads through NULL. The port panics, each
//!   with its own message ([`NO_REGISTRY_UPDATE`] and its siblings); the callers test or run after a create.
//! - **G-1** (`idworldmake_entrypoint_2`, a bug reproduced): after every removal the walk restarts at the *second* entry, so
//!   the entry at index 0 is never tested again. It is reachable when the first two entries have the same owner.

use super::{
    BounceEffect, ControllerEffect, FlameEffect, FlashAlphaEffect, GlowAlphaEffect, GlowEffect,
    LightEffect, MapMeshWave, MeshEffectHost, MeshFxState, ScrollEffect, TwinkleAlphaEffect,
    TwinkleColourEffect, TwinkleEffect, WaterEffect, WaveEffect, WibbleEffect,
};
use crate::actors::framework::world::MeshGroupsRef;

// =============================================================== T: the kinds

/// The callers' literals for [`MeshEffectHost`]: who holds the effect that is made (T1; the leaves wibble and bounce read it).
impl MeshEffectHost {
    /// 1: the map model's mesh effects (`gc/mapDll.c`).
    pub const MAP_MODEL: Self = Self(1);
    /// 2: a map section's (`gc/mapsects.c`).
    pub const MAP_SECTION: Self = Self(2);
    /// 3: the sky's (`gc/skyDll.c`).
    pub const SKY: Self = Self(3);
    /// 4: an actor's (the root's actor dispatch).
    pub const ACTOR: Self = Self(4);
}

/// T2 \[fixed O2\]. The kind of a map mesh effect: the type byte of an entry (+6), written only by `func_80800000_idworldmake`
/// from the literals of the two range tables. The discriminant is the original's type number and the bit of
/// [`MapMeshEffectKinds`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum MapMeshEffectKind {
    /// 0: `id/light.c`.
    Light = 0,
    /// 1: `id/scroll.c`.
    Scroll = 1,
    /// 2: the controller (`core2/1EC6180.c`).
    Controller = 2,
    /// 3: `id/water.c`.
    Water = 3,
    /// 4: `id/glow.c`.
    Glow = 4,
    /// 5: `id/wave.c`.
    Wave = 5,
    /// 6: `id/glowa.c`.
    GlowAlpha = 6,
    /// 7: `id/flash.c`.
    Flash = 7,
    /// 8: `id/flasha.c`.
    FlashAlpha = 8,
    /// 9: the map's wave (`core2/1EC6180.c`).
    MapWave = 9,
    /// 10: `id/wibble.c`.
    Wibble = 10,
    /// 11: `id/bounce.c`.
    Bounce = 11,
    /// 12: `id/twinkle.c`.
    Twinkle = 12,
    /// 13: `id/flame.c`.
    Flame = 13,
    /// 14: `id/twinklea.c`.
    TwinkleAlpha = 14,
    /// 15: `id/twinklecolour.c`.
    TwinkleColour = 15,
}

impl MapMeshEffectKind {
    /// The kind of a type number (the entry's +6); `None` beyond 15.
    #[must_use]
    pub fn from_number(number: u8) -> Option<Self> {
        Some(match number {
            0 => Self::Light,
            1 => Self::Scroll,
            2 => Self::Controller,
            3 => Self::Water,
            4 => Self::Glow,
            5 => Self::Wave,
            6 => Self::GlowAlpha,
            7 => Self::Flash,
            8 => Self::FlashAlpha,
            9 => Self::MapWave,
            10 => Self::Wibble,
            11 => Self::Bounce,
            12 => Self::Twinkle,
            13 => Self::Flame,
            14 => Self::TwinkleAlpha,
            15 => Self::TwinkleColour,
            _ => return None,
        })
    }

    /// H1 \[fixed\]. `idworldmake_entrypoint_0`'s ranges: the kind and the id within the kind's range for a mesh id; `None`
    /// outside every range. The ranges are tried in the original's order (they do not overlap); the second wibble range
    /// (0x834 to 0x897) counts from the first one's start, as the original's does.
    #[must_use]
    pub fn of_mesh_id(id: i16) -> Option<(Self, i32)> {
        let id = i32::from(id);
        let (kind, start) = match id {
            0x65..=0xC7 => (Self::Scroll, 0x64),
            0xC8..=0x12B => (Self::Light, 0xC8),
            0x12C..=0x18F => (Self::Water, 0x12C),
            0x190..=0x1F3 => (Self::Controller, 0x190),
            0x1F4..=0x257 => (Self::Glow, 0x1F4),
            0x258..=0x2BB => (Self::Controller, 0x258),
            0x2BC..=0x31F => (Self::Wave, 0x2BC),
            0x320..=0x383 => (Self::GlowAlpha, 0x320),
            0x384..=0x3E7 => (Self::FlashAlpha, 0x384),
            0x3E8..=0x44B => (Self::Flash, 0x3E8),
            0x44C..=0x4AF => (Self::MapWave, 0x44C),
            0x4B0..=0x6A3 => (Self::Wibble, 0x4B0),
            0x6A4..=0x707 => (Self::Bounce, 0x6A4),
            0x708..=0x76B => (Self::Twinkle, 0x708),
            0x76C..=0x7CF => (Self::Flame, 0x76C),
            0x7D0..=0x833 => (Self::TwinkleAlpha, 0x7D0),
            0x834..=0x897 => (Self::Wibble, 0x4B0),
            0x898..=0x8FB => (Self::TwinkleColour, 0x898),
            _ => return None,
        };
        Some((kind, id - start))
    }

    /// H2 \[fixed\]. `idworldmake_entrypoint_1`'s ranges, a subset of H1's: no twinkle alpha, no second wibble range, and the
    /// flame range ends at 0x7CE. A range id is any `int`.
    #[must_use]
    pub fn of_range_id(id: i32) -> Option<(Self, i32)> {
        let (kind, start) = match id {
            0x65..=0xC7 => (Self::Scroll, 0x64),
            0xC8..=0x12B => (Self::Light, 0xC8),
            0x12C..=0x18F => (Self::Water, 0x12C),
            0x190..=0x1F3 => (Self::Controller, 0x190),
            0x1F4..=0x257 => (Self::Glow, 0x1F4),
            0x258..=0x2BB => (Self::Controller, 0x258),
            0x2BC..=0x31F => (Self::Wave, 0x2BC),
            0x320..=0x383 => (Self::GlowAlpha, 0x320),
            0x384..=0x3E7 => (Self::FlashAlpha, 0x384),
            0x3E8..=0x44B => (Self::Flash, 0x3E8),
            0x44C..=0x4AF => (Self::MapWave, 0x44C),
            0x4B0..=0x6A3 => (Self::Wibble, 0x4B0),
            0x6A4..=0x707 => (Self::Bounce, 0x6A4),
            0x708..=0x76B => (Self::Twinkle, 0x708),
            0x76C..=0x7CE => (Self::Flame, 0x76C),
            0x898..=0x8FB => (Self::TwinkleColour, 0x898),
            _ => return None,
        };
        Some((kind, id - start))
    }
}

/// T3 \[fixed, §7 of the 4d interface\]. A set of map mesh effect kinds, one bit per kind: the mask of
/// `idworldmake_entrypoint_6`. The raw word is kept because `mapsects` passes a literal mask.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct MapMeshEffectKinds(pub u32);

impl MapMeshEffectKinds {
    /// The set of one kind.
    #[must_use]
    pub const fn of(kind: MapMeshEffectKind) -> Self {
        Self(1 << kind as u32)
    }

    /// Whether the mask holds the kind's bit.
    #[must_use]
    pub const fn contains(self, kind: MapMeshEffectKind) -> bool {
        self.0 & (1 << kind as u32) != 0
    }
}

/// The index of a map mesh effect in the registry (T6, O14: where the original has a pointer into its vector).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct MapEffectIndex(pub usize);

// =============================================================== T: the data

/// The effect data of the kind `FlashEffect` (`id/flash.c`): 4d L6's unit `flash` moved the type to `world::mesh_fx::flash`
/// (K0-D's stand-in was provisional); re-exported here.
pub use super::flash::FlashEffect;

/// T4 \[fixed O3\]. The 0xA0 bytes behind an entry's header: one variant per kind; the kind never changes after the create.
#[derive(Clone, Debug, PartialEq)]
pub enum MapEffectData {
    Light(LightEffect),
    Scroll(ScrollEffect),
    Controller(ControllerEffect),
    Water(WaterEffect),
    Glow(GlowEffect),
    Wave(WaveEffect),
    GlowAlpha(GlowAlphaEffect),
    Flash(FlashEffect),
    FlashAlpha(FlashAlphaEffect),
    MapWave(MapMeshWave),
    Wibble(WibbleEffect),
    Bounce(BounceEffect),
    Twinkle(TwinkleEffect),
    Flame(FlameEffect),
    TwinkleAlpha(TwinkleAlphaEffect),
    TwinkleColour(TwinkleColourEffect),
}

impl MapEffectData {
    /// The kind of the data.
    #[must_use]
    pub fn kind(&self) -> MapMeshEffectKind {
        match self {
            Self::Light(_) => MapMeshEffectKind::Light,
            Self::Scroll(_) => MapMeshEffectKind::Scroll,
            Self::Controller(_) => MapMeshEffectKind::Controller,
            Self::Water(_) => MapMeshEffectKind::Water,
            Self::Glow(_) => MapMeshEffectKind::Glow,
            Self::Wave(_) => MapMeshEffectKind::Wave,
            Self::GlowAlpha(_) => MapMeshEffectKind::GlowAlpha,
            Self::Flash(_) => MapMeshEffectKind::Flash,
            Self::FlashAlpha(_) => MapMeshEffectKind::FlashAlpha,
            Self::MapWave(_) => MapMeshEffectKind::MapWave,
            Self::Wibble(_) => MapMeshEffectKind::Wibble,
            Self::Bounce(_) => MapMeshEffectKind::Bounce,
            Self::Twinkle(_) => MapMeshEffectKind::Twinkle,
            Self::Flame(_) => MapMeshEffectKind::Flame,
            Self::TwinkleAlpha(_) => MapMeshEffectKind::TwinkleAlpha,
            Self::TwinkleColour(_) => MapMeshEffectKind::TwinkleColour,
        }
    }

    /// A fresh entry's data, before the init hook (the vector's new element: its untouched bytes are never read before they
    /// are written \[A\]).
    #[must_use]
    pub fn new(kind: MapMeshEffectKind) -> Self {
        match kind {
            MapMeshEffectKind::Light => Self::Light(LightEffect::default()),
            MapMeshEffectKind::Scroll => Self::Scroll(ScrollEffect::default()),
            MapMeshEffectKind::Controller => Self::Controller(ControllerEffect::default()),
            MapMeshEffectKind::Water => Self::Water(WaterEffect::default()),
            MapMeshEffectKind::Glow => Self::Glow(GlowEffect::default()),
            MapMeshEffectKind::Wave => Self::Wave(WaveEffect::default()),
            MapMeshEffectKind::GlowAlpha => Self::GlowAlpha(GlowAlphaEffect::default()),
            MapMeshEffectKind::Flash => Self::Flash(FlashEffect::default()),
            MapMeshEffectKind::FlashAlpha => Self::FlashAlpha(FlashAlphaEffect::default()),
            MapMeshEffectKind::MapWave => Self::MapWave(MapMeshWave::default()),
            MapMeshEffectKind::Wibble => Self::Wibble(WibbleEffect::default()),
            MapMeshEffectKind::Bounce => Self::Bounce(BounceEffect::default()),
            MapMeshEffectKind::Twinkle => Self::Twinkle(TwinkleEffect::default()),
            MapMeshEffectKind::Flame => Self::Flame(FlameEffect::default()),
            MapMeshEffectKind::TwinkleAlpha => Self::TwinkleAlpha(TwinkleAlphaEffect),
            MapMeshEffectKind::TwinkleColour => Self::TwinkleColour(TwinkleColourEffect::default()),
        }
    }
}

/// T5 \[fixed\]. One map mesh effect (an entry of 0xA8 bytes).
#[derive(Clone, Debug, PartialEq)]
pub struct MapMeshEffect {
    /// +0: the mesh groups the effect belongs to (a map layer's: the model's, a section's or the sky's).
    pub owner: MeshGroupsRef,
    /// +4: the mesh id.
    pub mesh: i16,
    /// +7 \[O1\]: the low byte of the `int` the setters get, as it comes; read through [`MapMeshEffect::is_enabled`].
    pub enabled: u8,
    /// +6 (the kind) and +8 (the leaf's data).
    pub data: MapEffectData,
}

impl MapMeshEffect {
    /// Whether the frame update runs the entry.
    #[must_use]
    pub fn is_enabled(&self) -> bool {
        self.enabled != 0
    }

    /// The entry's kind.
    #[must_use]
    pub fn kind(&self) -> MapMeshEffectKind {
        self.data.kind()
    }
}

/// T7 \[fixed R-field, O4\]. The map's mesh effects (`D_80127EF8`): a field of the root's [`MeshFx`](super::MeshFx).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapMeshEffects {
    /// The vector's entries; `None` before the first create and after [`free_map_mesh_effects`] (the original's NULL).
    pub entries: Option<Vec<MapMeshEffect>>,
}

/// The panic of `idworld_entrypoint_5` without a registry (glitch candidate: the original reads through NULL).
pub const NO_REGISTRY_UPDATE: &str = "map mesh effects: update without a registry";
/// The panic of `idworldmake_entrypoint_2` without a registry.
pub const NO_REGISTRY_REMOVE: &str = "map mesh effects: removal without a registry";
/// The panic of `idworldmake_entrypoint_5` without a registry.
pub const NO_REGISTRY_ENABLE: &str = "map mesh effects: enabling without a registry";
/// The panic of `idworldmake_entrypoint_6` without a registry.
pub const NO_REGISTRY_ENABLE_EXCEPT: &str =
    "map mesh effects: enabling except kinds without a registry";
/// The panic of `idworldmake_entrypoint_7` without a registry.
pub const NO_REGISTRY_ENABLE_MESH: &str = "map mesh effects: enabling a mesh without a registry";

impl MapMeshEffects {
    /// F1 \[fixed, O4, O14\]. `func_80800000_idworld`: the first entry of a kind with a mesh id; `None` without a registry.
    /// The mesh id is the entry's `s16` widened and compared with the `int`.
    #[must_use]
    #[doc(alias = "func_80800000_idworld")]
    pub fn find(&self, mesh: i32, kind: MapMeshEffectKind) -> Option<MapEffectIndex> {
        self.entries
            .as_ref()?
            .iter()
            .position(|entry| entry.kind() == kind && i32::from(entry.mesh) == mesh)
            .map(MapEffectIndex)
    }

    /// F2 \[fixed\]. `idworld_entrypoint_0`: the glow alpha (kind 6) of a mesh id (the original returns the entry's data).
    #[must_use]
    #[doc(alias = "idworld_entrypoint_0")]
    pub fn find_glow_alpha(&self, mesh: i32) -> Option<MapEffectIndex> {
        self.find(mesh, MapMeshEffectKind::GlowAlpha)
    }

    /// F2 \[fixed\]. `idworld_entrypoint_1`: the flash alpha (kind 8) of a mesh id.
    #[must_use]
    #[doc(alias = "idworld_entrypoint_1")]
    pub fn find_flash_alpha(&self, mesh: i32) -> Option<MapEffectIndex> {
        self.find(mesh, MapMeshEffectKind::FlashAlpha)
    }

    /// F2 \[fixed\]. `idworld_entrypoint_2`: the twinkle (kind 12) of a mesh id.
    #[must_use]
    #[doc(alias = "idworld_entrypoint_2")]
    pub fn find_twinkle(&self, mesh: i32) -> Option<MapEffectIndex> {
        self.find(mesh, MapMeshEffectKind::Twinkle)
    }

    /// F2 \[fixed\]. `idworld_entrypoint_3`: the controller (kind 2) of a mesh id.
    #[must_use]
    #[doc(alias = "idworld_entrypoint_3")]
    pub fn find_controller(&self, mesh: i32) -> Option<MapEffectIndex> {
        self.find(mesh, MapMeshEffectKind::Controller)
    }

    /// F3 \[fixed\]. `idworld_entrypoint_4`: the wibble (kind 10) of an owner and a mesh id; `None` without a registry.
    #[must_use]
    #[doc(alias = "idworld_entrypoint_4")]
    pub fn find_wibble(&self, owner: MeshGroupsRef, mesh: i32) -> Option<MapEffectIndex> {
        self.entries
            .as_ref()?
            .iter()
            .position(|entry| {
                entry.kind() == MapMeshEffectKind::Wibble
                    && owner == entry.owner
                    && i32::from(entry.mesh) == mesh
            })
            .map(MapEffectIndex)
    }

    /// The entry of an index.
    ///
    /// # Panics
    ///
    /// For an index beyond the vector (or without a registry).
    #[must_use]
    pub fn entry(&self, index: MapEffectIndex) -> &MapMeshEffect {
        &self
            .entries
            .as_ref()
            .expect("map mesh effects: an index without a registry")[index.0]
    }

    /// The entry of an index, to change.
    ///
    /// # Panics
    ///
    /// As [`MapMeshEffects::entry`].
    pub fn entry_mut(&mut self, index: MapEffectIndex) -> &mut MapMeshEffect {
        &mut self
            .entries
            .as_mut()
            .expect("map mesh effects: an index without a registry")[index.0]
    }

    /// F9 \[fixed C8\]. `idworldmake_entrypoint_5`: enables or disables every entry of an owner. The original stores the low
    /// byte of the `int` as it comes (O1).
    ///
    /// # Panics
    ///
    /// Without a registry ([`NO_REGISTRY_ENABLE`]).
    #[doc(alias = "idworldmake_entrypoint_5")]
    pub fn set_enabled(&mut self, owner: MeshGroupsRef, enabled: i32) {
        let entries = self.entries.as_mut().expect(NO_REGISTRY_ENABLE);
        for entry in entries.iter_mut().filter(|entry| owner == entry.owner) {
            entry.enabled = enabled as u8;
        }
    }

    /// F10 \[fixed C8\]. `idworldmake_entrypoint_6`: as [`MapMeshEffects::set_enabled`], but for the kinds that are not in
    /// `except`.
    ///
    /// # Panics
    ///
    /// Without a registry ([`NO_REGISTRY_ENABLE_EXCEPT`]).
    #[doc(alias = "idworldmake_entrypoint_6")]
    pub fn set_enabled_except(
        &mut self,
        owner: MeshGroupsRef,
        enabled: i32,
        except: MapMeshEffectKinds,
    ) {
        let entries = self.entries.as_mut().expect(NO_REGISTRY_ENABLE_EXCEPT);
        for entry in entries
            .iter_mut()
            .filter(|entry| owner == entry.owner && !except.contains(entry.kind()))
        {
            entry.enabled = enabled as u8;
        }
    }

    /// F11 \[fixed C8\]. `idworldmake_entrypoint_7`: enables or disables the entries of an owner and a mesh id.
    ///
    /// # Panics
    ///
    /// Without a registry ([`NO_REGISTRY_ENABLE_MESH`]).
    #[doc(alias = "idworldmake_entrypoint_7")]
    pub fn set_mesh_enabled(&mut self, owner: MeshGroupsRef, mesh: i32, enabled: i32) {
        let entries = self.entries.as_mut().expect(NO_REGISTRY_ENABLE_MESH);
        for entry in entries
            .iter_mut()
            .filter(|entry| owner == entry.owner && i32::from(entry.mesh) == mesh)
        {
            entry.enabled = enabled as u8;
        }
    }
}

// =============================================================== F: the world

/// The registry's world \[fixed in kind, narrowed in form\]: the root's state (`MapMeshEffects` is a field of `MeshFx`) and
/// the calls the registry makes outside its two overlays. The plan's wide `RegistryWorld` bound
/// (`MeshFxState + RootMeshFxWorld + EngineWorld + ModelRenderWorld + ...`) is replaced by this narrow trait, which the
/// concrete world implements by forwarding: the mesh ids to `ModelRenderWorld::mesh_group_ids`, the kinds' hooks to the
/// controller's and the wave's functions of the root and to the leaves' own functions as their units arrive.
pub trait RegistryWorld: MeshFxState {
    /// The mesh ids of an owner's groups, in the list's order (`_glidmake_entrypoint_1`, called with the owner still in the
    /// argument register).
    fn map_effect_mesh_ids(&mut self, owner: MeshGroupsRef) -> Vec<i16>;

    /// H3 \[fixed R-hook\]. The init hook of the data's kind (`D_80800AB0_idworldmake`, the init column): the id within the
    /// kind's range, the owner, the mesh id and the host.
    fn init_map_effect(
        &mut self,
        data: &mut MapEffectData,
        local_id: i32,
        owner: MeshGroupsRef,
        mesh: i16,
        host: MeshEffectHost,
    );

    /// H4 \[fixed R-hook\]. The update hook of the data's kind (`D_808002C0_idworld`): the owner and the mesh id.
    fn update_map_effect(&mut self, data: &mut MapEffectData, owner: MeshGroupsRef, mesh: i16);

    /// H5 \[fixed R-hook\]. The release hook of the data's kind (`D_80800AB0_idworldmake`, the release column).
    fn release_map_effect(&mut self, data: &mut MapEffectData);
}

/// Runs `hook` on the data of the entry `index`, taken out of the entry for the call and stored back (R-object).
fn with_entry_data<W: RegistryWorld, R>(
    world: &mut W,
    index: usize,
    hook: impl FnOnce(&mut W, &mut MapEffectData, MeshGroupsRef, i16) -> R,
) -> R {
    let entry = world
        .mesh_fx_mut()
        .map_effects
        .entry_mut(MapEffectIndex(index));
    let (owner, mesh) = (entry.owner, entry.mesh);
    let fresh = MapEffectData::new(entry.kind());
    let mut data = std::mem::replace(&mut entry.data, fresh);
    let result = hook(world, &mut data, owner, mesh);
    world
        .mesh_fx_mut()
        .map_effects
        .entry_mut(MapEffectIndex(index))
        .data = data;
    result
}

/// F4 \[fixed C2\]. `func_80800000_idworldmake`: appends an entry (the vector is made on the first one), enabled, then runs the
/// init hook of its kind on it.
#[doc(alias = "func_80800000_idworldmake")]
fn make_entry<W: RegistryWorld>(
    world: &mut W,
    owner: MeshGroupsRef,
    mesh: i16,
    kind: MapMeshEffectKind,
    local_id: i32,
    host: MeshEffectHost,
) {
    let entries = world
        .mesh_fx_mut()
        .map_effects
        .entries
        .get_or_insert_with(|| Vec::with_capacity(2));
    entries.push(MapMeshEffect {
        owner,
        mesh,
        enabled: 1,
        data: MapEffectData::new(kind),
    });
    let index = entries.len() - 1;
    with_entry_data(world, index, |world, data, owner, mesh| {
        world.init_map_effect(data, local_id, owner, mesh, host);
    });
}

/// F5 \[fixed C3\]. `idworldmake_entrypoint_0`: one entry for each mesh id of the owner's groups that lies in a range, in the
/// list's order.
#[doc(alias = "idworldmake_entrypoint_0")]
pub fn create_mesh_effects<W: RegistryWorld>(
    world: &mut W,
    owner: MeshGroupsRef,
    host: MeshEffectHost,
) {
    for id in world.map_effect_mesh_ids(owner) {
        if let Some((kind, local_id)) = MapMeshEffectKind::of_mesh_id(id) {
            make_entry(world, owner, id, kind, local_id, host);
        }
    }
}

/// F6 \[fixed C4\]. `idworldmake_entrypoint_1`: one entry for each group of the owner whose id is `mesh`, of the kind the
/// range id names (nothing for a range id outside every range). `range_id` and `mesh` are any `int`.
#[doc(alias = "idworldmake_entrypoint_1")]
pub fn create_mesh_effect_as<W: RegistryWorld>(
    world: &mut W,
    owner: MeshGroupsRef,
    range_id: i32,
    mesh: i32,
    host: MeshEffectHost,
) {
    for id in world.map_effect_mesh_ids(owner) {
        if mesh != i32::from(id) {
            continue;
        }
        if let Some((kind, local_id)) = MapMeshEffectKind::of_range_id(range_id) {
            make_entry(world, owner, id, kind, local_id, host);
        }
    }
}

/// F7 \[fixed C5; G-1\]. `idworldmake_entrypoint_2`: removes the entries of an owner. Each one is released, then erased
/// (ordered), and the walk restarts at the *second* entry, as the original's does: after a removal the entry at index 0 is not
/// tested again (G-1, a bug reproduced).
///
/// # Panics
///
/// Without a registry ([`NO_REGISTRY_REMOVE`]).
#[doc(alias = "idworldmake_entrypoint_2")]
pub fn remove_mesh_effects<W: RegistryWorld>(world: &mut W, owner: MeshGroupsRef) {
    let mut end = world
        .mesh_fx()
        .map_effects
        .entries
        .as_ref()
        .expect(NO_REGISTRY_REMOVE)
        .len();
    let mut index = 0;
    while index < end {
        if world
            .mesh_fx()
            .map_effects
            .entry(MapEffectIndex(index))
            .owner
            == owner
        {
            with_entry_data(world, index, |world, data, _, _| {
                world.release_map_effect(data)
            });
            let entries = world
                .mesh_fx_mut()
                .map_effects
                .entries
                .as_mut()
                .expect(NO_REGISTRY_REMOVE);
            entries.remove(index);
            end = entries.len();
            index = 0;
        }
        index += 1;
    }
}

/// F8 \[fixed C6\]. `idworldmake_entrypoint_3`: releases every entry in order, then frees the vector (no registry).
#[doc(alias = "idworldmake_entrypoint_3")]
pub fn free_map_mesh_effects<W: RegistryWorld>(world: &mut W) {
    let Some(len) = world.mesh_fx().map_effects.entries.as_ref().map(Vec::len) else {
        return;
    };
    for index in 0..len {
        with_entry_data(world, index, |world, data, _, _| {
            world.release_map_effect(data)
        });
    }
    world.mesh_fx_mut().map_effects.entries = None;
}

/// F8b \[fixed C6b\]. `idworldmake_entrypoint_4`: the registry's init hook; empty (the vector is made by the first entry).
#[doc(alias = "idworldmake_entrypoint_4")]
pub fn init_map_mesh_effects<W: RegistryWorld>(_world: &mut W) {}

/// F12 \[fixed C7\]. `idworld_entrypoint_5`: the update hook of every enabled entry, in order (one pass, Q-4dL6-5).
///
/// # Panics
///
/// Without a registry ([`NO_REGISTRY_UPDATE`]: the original reads through NULL; the frame's caller tests first).
#[doc(alias = "idworld_entrypoint_5")]
pub fn update_map_mesh_effects<W: RegistryWorld>(world: &mut W) {
    let end = world
        .mesh_fx()
        .map_effects
        .entries
        .as_ref()
        .expect(NO_REGISTRY_UPDATE)
        .len();
    for index in 0..end {
        if world
            .mesh_fx()
            .map_effects
            .entry(MapEffectIndex(index))
            .is_enabled()
        {
            with_entry_data(world, index, |world, data, owner, mesh| {
                world.update_map_effect(data, owner, mesh);
            });
        }
    }
}

/// The vertex kernels the mesh-effect leaves run over a mesh group (T8; the leaves `water`, `wave`, `wibble` and `flame` have theirs here, the others add their own variants as they are ported, G3), run by `LeafEffectsWorld::run_leaf_kernel`: each names the
/// original's callback (logged by its symbol) and borrows the state the original passes with it.
#[derive(Debug)]
pub enum LeafKernel<'a> {
    /// `idwater_entrypoint_0` ([`shift_water_vertex`](super::water::shift_water_vertex)), once per vertex (`_glid_entrypoint_2`).
    WaterShift(&'a super::water::WaterEffect),
    /// `idwave_entrypoint_0` ([`wave_vertices`](super::wave::wave_vertices)), once per run of vertices (`_glid_entrypoint_0`).
    WaveRun(&'a super::wave::WaveEffect),
    /// `idwibble_entrypoint_0` ([`wibble_vertices`](super::wibble::wibble_vertices)), once per run (`_glid_entrypoint_0`).
    WibbleRun(&'a super::wibble::WibbleEffect),
    /// `idflame_entrypoint_0` ([`sway_flame`](super::flame::sway_flame)), once per run (`_glid_entrypoint_0`).
    FlameSway(&'a super::flame::FlameEffect),
    /// `idflame_entrypoint_1` ([`insert_sorted_x`](super::flame::insert_sorted_x)), once per vertex (`_glid_entrypoint_2`), into the
    /// sorted vector of the x values the init gathers (the original's scratch vector). The original passes the flame's state with
    /// the callback (which does not read it).
    FlameCollect {
        /// The flame being started.
        flame: &'a super::flame::FlameEffect,
        /// The sorted x values, gathered by the callback.
        sorted: &'a mut Vec<i16>,
    },
    /// `idtwinkle_entrypoint_1` ([`pick_center`](super::twinkle::pick_center) on the twinkle's `pick`), once per vertex
    /// (`_glid_entrypoint_2`): the centre search of the twinkle.
    TwinklePick(&'a mut TwinkleEffect),
    /// `idtwinkle_entrypoint_0` ([`gather_point`](super::twinkle::gather_point)), once per vertex (`_glid_entrypoint_2`).
    TwinkleGather(&'a mut TwinkleEffect),
    /// `idtwinkle_entrypoint_2` ([`whiten_points`](super::twinkle::whiten_points)), once per run (`_glid_entrypoint_0`).
    TwinkleWhiten(&'a TwinkleEffect),
    /// `idtwinklea_entrypoint_3` ([`show_points`](super::twinkle::show_points)), once per run, with the points of the twinkle.
    TwinkleShow(&'a [super::twinkle::TwinklePoint]),
    /// `idtwinklecolour_entrypoint_1` ([`pick_center`](super::twinkle::pick_center) on the colour twinkle's `pick`), once per vertex:
    /// the centre search of the colour twinkle.
    TwinkleColourPick(&'a mut TwinkleColourEffect),
    /// `idtwinklecolour_entrypoint_0` ([`place_sparkle`](super::twinkle::place_sparkle)), once per vertex; the world's random draw
    /// is the one the callback takes.
    TwinkleColourPlace(&'a mut TwinkleColourEffect),
    /// `idtwinklecolour_entrypoint_2` ([`tint_sparkles`](super::twinkle::tint_sparkles)), once per run, with the world's palette
    /// ([`TwinklePaletteTable`](super::twinkle::TwinklePaletteTable)).
    TwinkleColourTint(&'a TwinkleColourEffect),
    /// `idflash_entrypoint_0` ([`brighten_colors`](super::flash::brighten_colors)) or, for the flash of the running actor,
    /// `idflashbaddie_entrypoint_0` (the source says which), once per run (`_glid_entrypoint_0`).
    FlashBrighten(&'a super::flash::FlashEffect, super::flash::FlashSource),
    /// `idflasha_entrypoint_0` ([`set_alpha`](super::flash::set_alpha)), once per run (`_glid_entrypoint_0`).
    FlashAlpha(&'a super::flash::FlashAlphaEffect),
    /// `idlight_entrypoint_0` ([`scale_colors`](super::light::scale_colors) with the light's level), once per run (`_glid_entrypoint_0`).
    LightScale(&'a super::light::LightEffect),
    /// `idscroll_entrypoint_0` ([`scroll_texture`](super::scroll::scroll_texture) with the scroll's texture offset), once per run
    /// (`_glid_entrypoint_0`).
    ScrollTexture(&'a super::scroll::ScrollEffect),
    /// `idglow_entrypoint_0` ([`scale_colors`](super::light::scale_colors) with the glow's level, a duplicate of the light's kernel),
    /// once per run (`_glid_entrypoint_0`).
    GlowScale(&'a super::glow::GlowEffect),
    /// `idglowa_entrypoint_0` ([`scale_alpha`](super::glow::scale_alpha) with the glow alpha's level), once per run
    /// (`_glid_entrypoint_0`).
    GlowAlpha(&'a super::glow::GlowAlphaEffect),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::mesh_fx::MeshFx;

    #[derive(Default)]
    struct TestWorld {
        fx: MeshFx,
        ids: Vec<i16>,
        log: Vec<String>,
    }

    impl MeshFxState for TestWorld {
        fn mesh_fx(&self) -> &MeshFx {
            &self.fx
        }
        fn mesh_fx_mut(&mut self) -> &mut MeshFx {
            &mut self.fx
        }
    }

    impl RegistryWorld for TestWorld {
        fn map_effect_mesh_ids(&mut self, _owner: MeshGroupsRef) -> Vec<i16> {
            self.ids.clone()
        }
        fn init_map_effect(
            &mut self,
            data: &mut MapEffectData,
            local_id: i32,
            owner: MeshGroupsRef,
            mesh: i16,
            host: MeshEffectHost,
        ) {
            // The entry keeps its kind while its data is out for the hook.
            let last = self
                .fx
                .map_effects
                .entries
                .as_ref()
                .unwrap()
                .last()
                .unwrap();
            assert_eq!(last.kind(), data.kind());
            self.log.push(format!(
                "init {:?} {local_id} {} {mesh} {}",
                data.kind(),
                owner.0,
                host.0
            ));
        }
        fn update_map_effect(&mut self, data: &mut MapEffectData, owner: MeshGroupsRef, mesh: i16) {
            let entries = self.fx.map_effects.entries.as_ref().unwrap();
            assert!(
                entries
                    .iter()
                    .any(|e| e.owner == owner && e.mesh == mesh && e.kind() == data.kind())
            );
            self.log
                .push(format!("update {:?} {} {mesh}", data.kind(), owner.0));
        }
        fn release_map_effect(&mut self, data: &mut MapEffectData) {
            let entries = self.fx.map_effects.entries.as_ref().unwrap();
            assert!(entries.iter().any(|e| e.kind() == data.kind()));
            self.log.push(format!("release {:?}", data.kind()));
        }
    }

    const A: MeshGroupsRef = MeshGroupsRef(1);
    const B: MeshGroupsRef = MeshGroupsRef(2);

    fn effect(owner: MeshGroupsRef, mesh: i16, kind: MapMeshEffectKind) -> MapMeshEffect {
        MapMeshEffect {
            owner,
            mesh,
            enabled: 1,
            data: MapEffectData::new(kind),
        }
    }

    fn world_with(entries: Vec<MapMeshEffect>) -> TestWorld {
        let mut world = TestWorld::default();
        world.fx.map_effects.entries = Some(entries);
        world
    }

    #[test]
    fn kind_ranges() {
        assert_eq!(MapMeshEffectKind::of_mesh_id(0x64), None);
        assert_eq!(
            MapMeshEffectKind::of_mesh_id(0x65),
            Some((MapMeshEffectKind::Scroll, 1))
        );
        assert_eq!(
            MapMeshEffectKind::of_mesh_id(0x834),
            Some((MapMeshEffectKind::Wibble, 0x384))
        );
        assert_eq!(
            MapMeshEffectKind::of_mesh_id(0x7D0),
            Some((MapMeshEffectKind::TwinkleAlpha, 0))
        );
        assert_eq!(MapMeshEffectKind::of_mesh_id(0x8FC), None);
        assert_eq!(
            MapMeshEffectKind::of_range_id(0x7CE),
            Some((MapMeshEffectKind::Flame, 0x62))
        );
        assert_eq!(MapMeshEffectKind::of_range_id(0x7CF), None);
        assert_eq!(MapMeshEffectKind::of_range_id(0x7D0), None);
        assert_eq!(MapMeshEffectKind::of_range_id(-5), None);
    }

    #[test]
    fn kinds_mask() {
        let mask = MapMeshEffectKinds::of(MapMeshEffectKind::Wibble);
        assert_eq!(mask.0, 1 << 10);
        assert!(mask.contains(MapMeshEffectKind::Wibble));
        assert!(!mask.contains(MapMeshEffectKind::Light));
    }

    #[test]
    fn create_in_list_order_and_init() {
        let mut world = TestWorld {
            ids: vec![0x65, 5, 0xC8, 0x4B1],
            ..TestWorld::default()
        };
        create_mesh_effects(&mut world, A, MeshEffectHost::ACTOR);
        let kinds: Vec<_> = world
            .fx
            .map_effects
            .entries
            .as_ref()
            .unwrap()
            .iter()
            .map(MapMeshEffect::kind)
            .collect();
        assert_eq!(
            kinds,
            [
                MapMeshEffectKind::Scroll,
                MapMeshEffectKind::Light,
                MapMeshEffectKind::Wibble
            ]
        );
        assert_eq!(world.log[0], "init Scroll 1 1 101 4");
        assert_eq!(world.log[2], "init Wibble 1 1 1201 4");
        assert!(world.fx.map_effects.entry(MapEffectIndex(0)).is_enabled());
    }

    #[test]
    fn create_as_matches_mesh() {
        let mut world = TestWorld {
            ids: vec![0x7CF, 0x100, 0x100],
            ..TestWorld::default()
        };
        create_mesh_effect_as(&mut world, A, 0x7CF, 0x7CF, MeshEffectHost::SKY);
        assert!(world.fx.map_effects.entries.is_none());
        create_mesh_effect_as(&mut world, A, 0x7CE, 0x100, MeshEffectHost::SKY);
        assert_eq!(world.fx.map_effects.entries.as_ref().unwrap().len(), 2);
        assert_eq!(world.log[0], "init Flame 98 1 256 3");
    }

    #[test]
    fn remove_restarts_at_second_entry() {
        let mut world = world_with(vec![
            effect(A, 1, MapMeshEffectKind::Light),
            effect(A, 2, MapMeshEffectKind::Light),
            effect(B, 3, MapMeshEffectKind::Light),
        ]);
        remove_mesh_effects(&mut world, A);
        let meshes: Vec<_> = world
            .fx
            .map_effects
            .entries
            .as_ref()
            .unwrap()
            .iter()
            .map(|e| e.mesh)
            .collect();
        assert_eq!(meshes, [2, 3]);
        assert_eq!(world.log.len(), 1);
    }

    #[test]
    fn free_releases_all_and_clears() {
        let mut world = world_with(vec![
            effect(A, 1, MapMeshEffectKind::Glow),
            effect(B, 2, MapMeshEffectKind::Water),
        ]);
        free_map_mesh_effects(&mut world);
        assert_eq!(world.log, ["release Glow", "release Water"]);
        assert!(world.fx.map_effects.entries.is_none());
        free_map_mesh_effects(&mut world);
        assert_eq!(world.log.len(), 2);
    }

    #[test]
    fn update_runs_enabled_only() {
        let mut world = world_with(vec![
            effect(A, 1, MapMeshEffectKind::Glow),
            effect(B, 2, MapMeshEffectKind::Water),
        ]);
        world.fx.map_effects.set_mesh_enabled(B, 2, 256);
        update_map_mesh_effects(&mut world);
        assert_eq!(world.log, ["update Glow 1 1"]);
    }

    #[test]
    #[should_panic(expected = "update without a registry")]
    fn update_without_registry_panics() {
        update_map_mesh_effects(&mut TestWorld::default());
    }

    #[test]
    fn typed_getters_find_their_kind() {
        let fx = MapMeshEffects {
            entries: Some(vec![
                effect(A, 9, MapMeshEffectKind::Flash),
                effect(A, 9, MapMeshEffectKind::MapWave),
                effect(A, 9, MapMeshEffectKind::Water),
                effect(A, 9, MapMeshEffectKind::GlowAlpha),
                effect(A, 9, MapMeshEffectKind::FlashAlpha),
                effect(A, 9, MapMeshEffectKind::Twinkle),
                effect(A, 9, MapMeshEffectKind::Controller),
                effect(A, 9, MapMeshEffectKind::Flame),
            ]),
        };
        assert_eq!(fx.find_glow_alpha(9), Some(MapEffectIndex(3)));
        assert_eq!(fx.find_flash_alpha(9), Some(MapEffectIndex(4)));
        assert_eq!(fx.find_twinkle(9), Some(MapEffectIndex(5)));
        assert_eq!(fx.find_controller(9), Some(MapEffectIndex(6)));
        assert_eq!(
            fx.find(9, MapMeshEffectKind::Flame),
            Some(MapEffectIndex(7))
        );
        assert_eq!(fx.find(8, MapMeshEffectKind::Flame), None);
    }

    #[test]
    fn setters_and_finders() {
        let mut fx = MapMeshEffects {
            entries: Some(vec![
                effect(A, 7, MapMeshEffectKind::Wibble),
                effect(B, 7, MapMeshEffectKind::Twinkle),
            ]),
        };
        assert_eq!(fx.find_wibble(B, 7), None);
        assert_eq!(fx.find_wibble(A, 7), Some(MapEffectIndex(0)));
        assert_eq!(fx.find_twinkle(7), Some(MapEffectIndex(1)));
        assert_eq!(fx.find_controller(7), None);
        assert_eq!(fx.find_glow_alpha(7), None);
        assert_eq!(fx.find_flash_alpha(7), None);
        fx.set_enabled_except(A, 0, MapMeshEffectKinds::of(MapMeshEffectKind::Light));
        assert!(!fx.entry(MapEffectIndex(0)).is_enabled());
        fx.set_enabled(A, 2);
        assert_eq!(fx.entry(MapEffectIndex(0)).enabled, 2);
        fx.set_enabled_except(A, 0, MapMeshEffectKinds::of(MapMeshEffectKind::Wibble));
        assert_eq!(fx.entry(MapEffectIndex(0)).enabled, 2);
        assert_eq!(
            MapMeshEffects::default().find(1, MapMeshEffectKind::Light),
            None
        );
    }
}
