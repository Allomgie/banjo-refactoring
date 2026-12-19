//! The expression of an actor's face (`overlays/su/expression.c`,
//! `expressjoint.c`, `expressmorph.c`): wave 4a, group 1 (`expression.md`,
//! §6). Filled by that unit: the model table, the header of an actor's
//! expression block, the look-at and the component's acquire, release and
//! update. [`joint`] and [`morph`] hold the two kinds of presets.
//!
//! Step K0-g1 ports `func_80800CF4_suexpression` ([`ExpressionModels::get`])
//! and `suexpression_entrypoint_20` ([`Actor::expression`]). Step K1 ports
//! `suexpression_entrypoint_1` ([`ExpressionModels::override_capacity`]),
//! `suexpression_entrypoint_19` ([`apply_look_at`]),
//! `suexpressjoint_entrypoint_4` ([`joint::apply_joint_pose`]) and
//! `suexpressmorph_entrypoint_2` with `suexpression_entrypoint_11`
//! ([`morph::apply_morph`]), with the getters of the block they read
//! ([`ExpressionBlock`]'s header and its two parts) and the types of the
//! tables ([`ExpressionTables`]). Step K1-c1b compares the four draw-time
//! functions against the original (specifications `expression_calls.toml`,
//! `expression_joint.toml` and `expression_morph.toml`).
//!
//! **The rest (step R-expression)** adds the setters of the three views and
//! the other functions of the unit: the head height
//! ([`ExpressionModels::head_height`]) and the head's position
//! ([`head_position`]), the block's size ([`ExpressionTables::layout`]), the
//! component's set-up ([`ExpressionBlock::set_presets`],
//! [`ExpressionBlock::set_morph_enabled`], [`ExpressionBlock::init`],
//! [`Actor::acquire_expression`], [`Actor::release_expression`]), the setters
//! a kind calls ([`ExpressionBlock::set_look_limits`],
//! [`ExpressionBlock::set_head_shares`], [`ExpressionBlock::set_range`],
//! [`ExpressionBlock::set_look_pause`],
//! [`ExpressionBlock::ignore_dialog_once`], and the getter
//! [`ExpressionBlock::look_angles`]), the look-at's step
//! ([`ExpressionBlock::look_towards`], [`ExpressionBlock::decay_look`]) and
//! the per-frame update ([`update_expression`]). Four plan functions that the
//! coordinator's list of the rest left out (`suexpression_entrypoint_12`, `_15`,
//! `_16` and `func_808000EC_suexpressmorph`) are ported with the rest, since
//! the update needs them.
//!
//! - **\[E\]** The model table `D_80800D60_suexpression` is ROM content (200
//!   rows of 6 bytes in the overlay's data); `bt_game` loads it into
//!   [`ExpressionModels`] (Q-g1-13). The original's rows past `MODEL_COUNT`
//!   are not rows: `get` answers `None` for a model outside
//!   `FIRST_MODEL..FIRST_MODEL + MODEL_COUNT`.
//! - **\[A\]** The loaded table holds at least `MODEL_COUNT` rows; the
//!   original reads its data table without a bound check of its own.
//! - **\[E\]** The block is the actor's local-data block of its expression
//!   slot; the three views read and write its bytes at once (a stop between
//!   two stores leaves the stores before it, as in the original; the two
//!   setters with two conversions differ: `set_head_shares` stores the first
//!   share before it converts the second, `set_look_limits` converts both
//!   limits first, as the original's code does). Its fields, by offset:
//!   the header at +0x00 (see [`ExpressionBlock`]), then the morph and joint
//!   parts at the offsets the header names.
//! - **\[E\]** The functions that mix up-calls and stores
//!   ([`update_expression`] and its helpers) ask the world first, in the
//!   original's order, and then call the block's method with the answers
//!   (expression.md §6, the up-call split): no store of the block lies
//!   between the up-calls of one part, and each up-call depends on the block
//!   only through fields read before it.
//! - **\[D\]** `suexpression_entrypoint_5` (the morph part's enabled byte)
//!   is declared with one parameter, the block; the assembly passes the
//!   caller's second register through to `suexpressmorph_entrypoint_4`, which
//!   stores it. The port takes the byte as a parameter
//!   ([`ExpressionBlock::set_morph_enabled`]).
//! - **\[D\]** `suexpression_entrypoint_8` calls `func_80100094` with no
//!   arguments; the assembly passes the actor and the slot on. The port asks
//!   whether the slot has a block.
//! - **\[G\]** `suexpression_entrypoint_2` with a model row that has a head
//!   point, for an actor that was drawn in this frame, reads the point from
//!   the marker's point buffer. A marker without a buffer (the original reads
//!   through NULL) panics ("expression head position: the drawn actor has no
//!   point buffer").
//! - **\[G\]** The slot of `suexpression_entrypoint_7` is 0 to 2 (the
//!   actor has three local-data blocks); a larger slot panics in
//!   [`Actor::resize_local_data`] where the original writes past the three
//!   handles.
//! - **\[A\]** The world functions take the actor's index and find the block
//!   through the actor's expression slot ([`Actor::expression`]): a kind always
//!   passes its own actor's block (the 55 kinds that acquire an expression keep
//!   the pointer `suexpression_entrypoint_7` returns or ask
//!   `suexpression_entrypoint_20`).

use super::array::{Actor, ActorIndex};
use super::markers::MarkerId;
use super::metrics::model_centre;
use super::world::{ActorWorld, EngineWorld, ModelRenderWorld, ModelWorld, PlayerWorld};
use crate::actors::framework::animation::posing::bone_overrides_of;
use crate::actors::player::AnchorId;
use crate::subsystems::dialog::DialogWorld;
use bt_core::math::angle::{pitch_between_points, yaw_towards_point};
use bt_core::math::float::{truncate_to_i32, truncate_to_u32};
use bt_core::math::scalar::wrap_angle_near;
use bt_core::math::trig::normalize_degrees_signed;
use bt_core::math::vec3::{Vec3, distance_squared};
use bt_render::model::bone_overrides::OverrideKind;

pub mod joint;
pub mod morph;

use joint::{JointBlock, JointPreset};
use morph::{MorphBlock, MorphPreset};

/// A row of the model table: what the look-at needs of a model with a
/// face.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ExpressionModel {
    /// The height of the head above the actor's position, in whole units,
    /// at scale 1 (+0x00).
    pub head_height: i16,
    /// The point of the actor's point buffer the head is at (+0x02); -1 for
    /// none.
    pub head_point: i16,
    /// The capacity of the list of bone overrides the model gets (+0x04).
    pub override_capacity: u8,
}

/// The model table: a row per model from [`FIRST_MODEL`](Self::FIRST_MODEL)
/// on (`D_80800D60_suexpression`; ROM content, loaded at run time).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ExpressionModels(pub Vec<ExpressionModel>);

impl ExpressionModels {
    /// The first model with a row (the code's constant).
    pub const FIRST_MODEL: i32 = 0xC;
    /// The number of models with a row (the code's constant).
    pub const MODEL_COUNT: u32 = 0xC6;

    /// The row of a model; `None` for a model outside the table.
    ///
    /// # Panics
    ///
    /// If the loaded table is shorter than [`MODEL_COUNT`](Self::MODEL_COUNT)
    /// rows.
    #[doc(alias = "func_80800CF4_suexpression")]
    pub fn get(&self, model: i32) -> Option<&ExpressionModel> {
        let index = model.wrapping_sub(Self::FIRST_MODEL) as u32;
        if index >= Self::MODEL_COUNT {
            return None;
        }
        Some(&self.0[index as usize])
    }
}

impl ExpressionModels {
    /// The height of a model's head above the actor's position at scale 1:
    /// the row's first halfword; 0.0 for a model without a row. Only the low
    /// byte of a model id is looked up (the original's parameter is a `u8`).
    #[doc(alias = "suexpression_entrypoint_0")]
    pub fn head_height(&self, model: u8) -> f32 {
        self.get(i32::from(model))
            .map_or(0.0, |row| f32::from(row.head_height))
    }

    /// The capacity of the list of bone overrides a model gets: the row's
    /// byte (+0x04); 0 for a model without a row. Only the low byte of a model
    /// id is looked up (the original's parameter is a `u8`).
    #[doc(alias = "suexpression_entrypoint_1")]
    pub fn override_capacity(&self, model: u8) -> u32 {
        self.get(i32::from(model))
            .map_or(0, |row| u32::from(row.override_capacity))
    }
}

/// The three tables of the expression, loaded from the ROM by `bt_game`
/// (ROM content; Q-g1-13).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExpressionTables {
    /// The model table.
    pub models: ExpressionModels,
    /// The joint presets (`D_80801818_suexpressjoint`).
    pub joints: Vec<JointPreset>,
    /// The morph presets (`D_80801320_suexpressmorph`).
    pub morphs: Vec<MorphPreset>,
}

/// The tables of the expression, as the world holds them.
pub trait ExpressionWorld {
    /// The tables (ROM content, loaded by `bt_game`).
    fn expression_tables(&self) -> &ExpressionTables;
}

/// The sizes of the three parts of an expression block, each a multiple of
/// four (T9): the header, the morph part and the joint part; the morph part
/// comes first. A part of size 0 is not in the block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExpressionLayout {
    /// The header's size.
    pub header: usize,
    /// The morph part's size.
    pub morph: usize,
    /// The joint part's size.
    pub joint: usize,
}

impl ExpressionTables {
    /// The sizes of the parts of the block of a model: the header, then the
    /// morph part and the joint part of the model's presets (0 for a preset
    /// the model does not have), each rounded up to four.
    #[doc(alias = "suexpression_entrypoint_3")]
    pub fn layout(&self, model: i16) -> ExpressionLayout {
        let rounded = |size: usize| (size + 3) & !3;
        ExpressionLayout {
            header: rounded(ExpressionBlock::HEADER_SIZE),
            morph: rounded(self.morph_size(model)),
            joint: rounded(self.joint_size(model)),
        }
    }
}

/// What the dialog box asks of its speaker in this frame (T13), given to a part
/// whose actor's model is the speaker.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DialogRequest {
    /// The expression the dialog asks for, plus one (`func_800D52A4`); 0 for
    /// none.
    pub expression: i32,
    /// Whether a line started in this frame (`func_800D5298`).
    pub line_started: bool,
}

/// A view of an actor's expression block, the local-data block the kind keeps
/// its expression in: the header (0x14 bytes), then the morph and joint
/// parts. Every setter stores at once.
pub struct ExpressionBlock<'a> {
    bytes: &'a mut [u8],
}

impl<'a> ExpressionBlock<'a> {
    /// The size of the header.
    pub const HEADER_SIZE: usize = 0x14;

    /// The view of a block's bytes.
    pub fn new(bytes: &'a mut [u8]) -> ExpressionBlock<'a> {
        ExpressionBlock { bytes }
    }

    fn half(&self, at: usize) -> i16 {
        i16::from_be_bytes([self.bytes[at], self.bytes[at + 1]])
    }

    /// The offset of the joint part from the block's start (+0x00); 0 for
    /// none.
    pub fn joint_offset(&self) -> i16 {
        self.half(0)
    }

    /// The offset of the morph part from the block's start (+0x02); 0 for
    /// none.
    pub fn morph_offset(&self) -> i16 {
        self.half(2)
    }

    /// How far the head is turned to the side, in whole degrees (+0x04).
    pub fn look_yaw(&self) -> i16 {
        self.half(4)
    }

    /// The limit of the yaw (+0x06).
    pub fn yaw_limit(&self) -> i16 {
        self.half(6)
    }

    /// How far the head is turned up or down, in whole degrees (+0x08).
    pub fn look_pitch(&self) -> i16 {
        self.half(8)
    }

    /// The limit of the pitch (+0x0A).
    pub fn pitch_limit(&self) -> i16 {
        self.half(0xA)
    }

    /// The low byte of the model (+0x0D): what the model table is indexed by.
    pub fn model(&self) -> u8 {
        self.bytes[0xD]
    }

    /// The head's shares of the yaw and the pitch, in percent (+0x10, +0x11);
    /// the rest goes to the neck.
    pub fn head_shares(&self) -> (u8, u8) {
        (self.bytes[0x10], self.bytes[0x11])
    }

    /// The range of the look-at, in whole units; 0 for no limit (+0x0E).
    pub fn range(&self) -> i16 {
        self.half(0xE)
    }

    /// Whether the block follows the dialog (+0x12; any byte but 0). The
    /// original stores only 0 and 1.
    pub fn follows_dialog(&self) -> bool {
        self.bytes[0x12] != 0
    }

    /// The look pause (+0x13; the byte as it was stored): 0 looks at the
    /// player, 1 and more do not; 1 ends with the frame it is seen in.
    pub fn look_pause(&self) -> u8 {
        self.bytes[0x13]
    }

    fn set_half(&mut self, at: usize, value: i16) {
        self.bytes[at..at + 2].copy_from_slice(&value.to_be_bytes());
    }

    /// Stores the offset of the joint part (+0x00).
    pub fn set_joint_offset(&mut self, offset: i16) {
        self.set_half(0, offset);
    }

    /// Stores the offset of the morph part (+0x02).
    pub fn set_morph_offset(&mut self, offset: i16) {
        self.set_half(2, offset);
    }

    /// Stores the head's turn to the side (+0x04).
    pub fn set_look_yaw(&mut self, yaw: i16) {
        self.set_half(4, yaw);
    }

    /// Stores the limit of the yaw (+0x06).
    pub fn set_yaw_limit(&mut self, limit: i16) {
        self.set_half(6, limit);
    }

    /// Stores the head's turn up or down (+0x08).
    pub fn set_look_pitch(&mut self, pitch: i16) {
        self.set_half(8, pitch);
    }

    /// Stores the limit of the pitch (+0x0A).
    pub fn set_pitch_limit(&mut self, limit: i16) {
        self.set_half(0xA, limit);
    }

    /// Stores the block's model (+0x0C; the low byte at +0x0D is what the
    /// model table is indexed by).
    pub fn set_model(&mut self, model: i16) {
        self.set_half(0xC, model);
    }

    /// Stores the head's share of the yaw, in percent (+0x10).
    pub fn set_yaw_share(&mut self, share: u8) {
        self.bytes[0x10] = share;
    }

    /// Stores the head's share of the pitch, in percent (+0x11).
    pub fn set_pitch_share(&mut self, share: u8) {
        self.bytes[0x11] = share;
    }

    /// Stores whether the block follows the dialog (+0x12; 0 or 1).
    pub fn set_follows_dialog(&mut self, follows: bool) {
        self.bytes[0x12] = u8::from(follows);
    }

    /// Sets the presets up for an id: the morph part's first, then the joint
    /// part's, each only if the block has it. The parts are not initialised
    /// again; a preset of another size is the caller's risk.
    #[doc(alias = "suexpression_entrypoint_4")]
    pub fn set_presets(&mut self, tables: &ExpressionTables, id: i16) {
        if let Some(mut morph) = self.morph() {
            morph.set_preset(tables, id);
        }
        if let Some(mut joint) = self.joint() {
            joint.set_preset(tables, id);
        }
    }

    /// Stores whether the morph part is applied, if the block has one (the
    /// byte as it comes; see [`MorphBlock::enabled`]). The original takes the
    /// byte in the caller's second register (see the module's documentation).
    #[doc(alias = "suexpression_entrypoint_5")]
    pub fn set_morph_enabled(&mut self, enabled: u8) {
        if let Some(mut morph) = self.morph() {
            morph.set_enabled(enabled);
        }
    }

    /// Initialises a freshly made block of a layout: the offsets of the two
    /// parts (0 for a part of size 0; the morph part follows the header and
    /// the joint part the morph part), the parts for the model (the morph
    /// part first), and the header: no look, both shares 75 percent, follows
    /// the dialog, no range, no pause, the model. The model is the preset's id
    /// the parts look for.
    ///
    /// # Panics
    ///
    /// If a part is there but the model is no id of its table (the original
    /// reads the preset before the table); a layout from
    /// [`ExpressionTables::layout`] never gives one. As
    /// [`ExpressionBlock::morph`] for offsets beyond the block.
    #[doc(alias = "suexpression_entrypoint_6")]
    pub fn init(&mut self, tables: &ExpressionTables, model: i16, layout: ExpressionLayout) {
        let morph_offset = if layout.morph == 0 { 0 } else { layout.header };
        self.set_morph_offset(morph_offset as i16);
        let joint_offset = if layout.joint == 0 {
            0
        } else {
            layout.header + layout.morph
        };
        self.set_joint_offset(joint_offset as i16);
        if self.morph_offset() != 0 {
            self.morph()
                .expect("a morph part with an offset")
                .init(tables, model);
        }
        if self.joint_offset() != 0 {
            self.joint()
                .expect("a joint part with an offset")
                .init(tables, model);
        }
        self.set_yaw_limit(0);
        self.set_look_yaw(0);
        self.set_pitch_limit(0);
        self.set_look_pitch(0);
        self.set_yaw_share(75);
        self.set_pitch_share(75);
        self.set_follows_dialog(true);
        self.set_range(0);
        self.set_look_pause(0);
        self.set_model(model);
    }

    /// Makes the block ignore the dialog until the next frame's update (which
    /// sets it to follow again).
    #[doc(alias = "suexpression_entrypoint_9")]
    pub fn ignore_dialog_once(&mut self) {
        self.set_follows_dialog(false);
    }

    /// Sets the limits of the head's turn, in whole degrees: the yaw's and
    /// the pitch's, each cut to a whole number and kept in 16 bits. Both are
    /// converted before the first is stored (the original's code does the two
    /// conversions first; the plan's order, a store between them, is the one
    /// of `suexpression_entrypoint_14`).
    ///
    /// # Panics
    ///
    /// If a limit is NaN, infinite, subnormal or outside the `i32` range (the
    /// console stops there); nothing is stored then.
    #[doc(alias = "suexpression_entrypoint_12")]
    pub fn set_look_limits(&mut self, yaw_limit: f32, pitch_limit: f32) {
        let yaw = truncate_to_i32(yaw_limit);
        let pitch = truncate_to_i32(pitch_limit);
        self.set_yaw_limit(yaw as i16);
        self.set_pitch_limit(pitch as i16);
    }

    /// How far the head is turned, in whole degrees: to the side, and up or
    /// down.
    #[doc(alias = "suexpression_entrypoint_13")]
    pub fn look_angles(&self) -> (f32, f32) {
        (f32::from(self.look_yaw()), f32::from(self.look_pitch()))
    }

    /// Sets the head's shares of the yaw and the pitch, from fractions
    /// (1.0 is all the head, 0.0 all the neck): each is 100 times the
    /// fraction, cut to a whole number and kept in 8 bits. The yaw's share is
    /// stored before the pitch's is converted.
    ///
    /// # Panics
    ///
    /// If a product is NaN, infinite, subnormal or outside the `u32` range
    /// (the console stops there); the share before it is stored.
    #[doc(alias = "suexpression_entrypoint_14")]
    pub fn set_head_shares(&mut self, yaw_share: f32, pitch_share: f32) {
        self.set_yaw_share(truncate_to_u32(100.0 * yaw_share) as u8); // lint: allow(float-as-int) int to narrow integer
        self.set_pitch_share(truncate_to_u32(100.0 * pitch_share) as u8); // lint: allow(float-as-int) int to narrow integer
    }

    /// Sets the range of the look-at (the low 16 bits; 0 for no limit).
    #[doc(alias = "suexpression_entrypoint_17")]
    pub fn set_range(&mut self, range: u32) {
        self.set_half(0xE, range as i16);
    }

    /// Sets the look pause (the low 8 bits): 0 looks at the player, 1 pauses
    /// for this frame's update, any other value until it is set again.
    #[doc(alias = "suexpression_entrypoint_18")]
    pub fn set_look_pause(&mut self, pause: u32) {
        self.bytes[0x13] = pause as u8;
    }

    /// One step of the look-at towards a point: eases the head's turn
    /// ([`look_yaw`](Self::look_yaw), [`look_pitch`](Self::look_pitch)) 10
    /// percent of the way to the direction of `target` seen from `head`, within
    /// the limits, and lets it decay (by 3 percent) when the target lies beyond
    /// 1.5 times a limit.
    ///
    /// `facing_yaw` and `facing_pitch` are the angles the actor itself faces
    /// (the marker's rotation, whole degrees). The directions are compared in
    /// degrees around those angles (wrapped to within 180 of them). Each
    /// easing step is cut to whole degrees (a dead zone around the target is
    /// behaviour), and a step is only taken while the yaw is within its limit
    /// (the pitch's easing lies inside the yaw's branch: it is only taken
    /// while the yaw is within its limit, too). A yaw limit of 0 skips the
    /// easing of both angles, a pitch limit of 0 the pitch's. The yaw is
    /// stored before the pitch's computation starts, and each store is made
    /// when its conversion is done.
    ///
    /// # Panics
    ///
    /// If an angle or a step is not a number the console converts (the
    /// directions of NaN, or a stop in an angle's wrapping); the stores before
    /// it are made.
    #[doc(alias = "suexpression_entrypoint_15")]
    pub fn look_towards(&mut self, head: &Vec3, target: &Vec3, facing_yaw: f32, facing_pitch: f32) {
        // The yaw of a target straight above or below is 0.
        let angle_yaw = yaw_towards_point(head, target).unwrap_or(0.0);
        let centre_yaw = normalize_degrees_signed(facing_yaw);
        let angle_yaw = wrap_angle_near(angle_yaw, centre_yaw);
        let yaw_limit = f32::from(self.yaw_limit());
        if angle_yaw < yaw_limit + centre_yaw
            && centre_yaw - yaw_limit < angle_yaw
            && self.yaw_limit() != 0
        {
            let mut yaw = f32::from(self.look_yaw());
            if yaw + centre_yaw < angle_yaw && self.look_yaw() < self.yaw_limit() {
                let step = (angle_yaw - (yaw + centre_yaw)) * 0.1;
                self.set_look_yaw(truncate_to_i32(yaw + step) as i16);
                yaw = f32::from(self.look_yaw());
            }
            if angle_yaw < yaw + centre_yaw
                && -i32::from(self.yaw_limit()) < i32::from(self.look_yaw())
            {
                let back = ((yaw + centre_yaw) - angle_yaw) * 0.1;
                self.set_look_yaw(truncate_to_i32(yaw - back) as i16);
            }
            let angle_pitch = pitch_between_points(head, target);
            let centre_pitch = normalize_degrees_signed(facing_pitch);
            let angle_pitch = wrap_angle_near(angle_pitch, centre_pitch);
            let pitch_limit = f32::from(self.pitch_limit());
            if angle_pitch < pitch_limit + centre_pitch
                && centre_pitch - pitch_limit < angle_pitch
                && self.pitch_limit() != 0
            {
                let mut pitch = f32::from(self.look_pitch());
                if pitch + centre_pitch < angle_pitch && self.look_pitch() < self.pitch_limit() {
                    let step = (angle_pitch - (pitch + centre_pitch)) * 0.1;
                    self.set_look_pitch(truncate_to_i32(pitch + step) as i16);
                    pitch = f32::from(self.look_pitch());
                }
                if angle_pitch < pitch + centre_pitch
                    && -i32::from(self.pitch_limit()) < i32::from(self.look_pitch())
                {
                    let back = ((pitch + centre_pitch) - angle_pitch) * 0.1;
                    self.set_look_pitch(truncate_to_i32(pitch - back) as i16);
                }
            }
            let pitch_limit = f32::from(self.pitch_limit());
            if pitch_limit * 1.5 + centre_pitch <= angle_pitch
                || angle_pitch <= centre_pitch - pitch_limit * 1.5
            {
                let pitch = f32::from(self.look_pitch());
                self.set_look_pitch(truncate_to_i32(pitch * 0.97) as i16); // lint: allow(float-as-int) int to narrow integer
            }
        }
        let yaw_limit = f32::from(self.yaw_limit());
        if yaw_limit * 1.5 + centre_yaw <= angle_yaw || angle_yaw <= centre_yaw - yaw_limit * 1.5 {
            let yaw = f32::from(self.look_yaw());
            self.set_look_yaw(truncate_to_i32(yaw * 0.97) as i16); // lint: allow(float-as-int) int to narrow integer
            let pitch = f32::from(self.look_pitch());
            self.set_look_pitch(truncate_to_i32(pitch * 0.97) as i16); // lint: allow(float-as-int) int to narrow integer
        }
    }

    /// Lets the head's turn decay: each of the two angles loses 3 percent,
    /// cut to a whole number (the yaw first).
    ///
    /// # Panics
    ///
    /// Never for the stored values (`i16`); the conversions cannot stop.
    #[doc(alias = "suexpression_entrypoint_16")]
    pub fn decay_look(&mut self) {
        self.set_look_yaw(truncate_to_i32(f32::from(self.look_yaw()) * 0.97) as i16); // lint: allow(float-as-int) int to narrow integer
        self.set_look_pitch(truncate_to_i32(f32::from(self.look_pitch()) * 0.97) as i16); // lint: allow(float-as-int) int to narrow integer
    }

    /// Whether any of the four look fields is not 0.
    pub fn is_looking(&self) -> bool {
        self.look_yaw() != 0
            || self.yaw_limit() != 0
            || self.look_pitch() != 0
            || self.pitch_limit() != 0
    }

    /// The joint part; `None` without one.
    ///
    /// # Panics
    ///
    /// If the offset lies beyond the block.
    pub fn joint(&mut self) -> Option<JointBlock<'_>> {
        let offset = usize::try_from(self.joint_offset())
            .ok()
            .filter(|o| *o != 0)?;
        Some(JointBlock::new(&mut self.bytes[offset..]))
    }

    /// The morph part; `None` without one.
    ///
    /// # Panics
    ///
    /// If the offset lies beyond the block.
    pub fn morph(&mut self) -> Option<MorphBlock<'_>> {
        let offset = usize::try_from(self.morph_offset())
            .ok()
            .filter(|o| *o != 0)?;
        Some(MorphBlock::new(&mut self.bytes[offset..]))
    }

    /// The block's bytes.
    pub fn bytes(&self) -> &[u8] {
        self.bytes
    }

    /// The block's bytes, to change them.
    pub fn bytes_mut(&mut self) -> &mut [u8] {
        self.bytes
    }
}

impl Actor {
    /// The actor's expression block: the local-data block its expression slot
    /// names; `None` for an actor without an expression, or whose slot has no
    /// block.
    #[doc(alias = "suexpression_entrypoint_20")]
    pub fn expression(&mut self) -> Option<ExpressionBlock<'_>> {
        let slot = self.components.expression_slot()?;
        self.local_data_mut(slot).map(ExpressionBlock::new)
    }
}

impl Actor {
    /// Makes the actor's expression block in a local-data slot (0 to 2) for a
    /// model: lays the block out ([`ExpressionTables::layout`]), makes the
    /// slot's block that big (a block that exists is resized, and its new
    /// bytes are zero), initialises it ([`ExpressionBlock::init`]) and stores
    /// the slot in the actor's expression bits (plus one).
    ///
    /// # Panics
    ///
    /// For a slot of 3 or more (see the module's documentation).
    #[doc(alias = "suexpression_entrypoint_7")]
    pub fn acquire_expression(&mut self, tables: &ExpressionTables, slot: usize, model: i16) {
        let layout = tables.layout(model);
        let size = (layout.joint + layout.morph + layout.header) as u32;
        let block = self
            .resize_local_data(slot, size)
            .expect("an expression block is never empty");
        ExpressionBlock::new(block).init(tables, model, layout);
        self.components.set_expression_slot(Some(slot));
    }

    /// Frees the expression block in a local-data slot (if it has one) and
    /// clears the actor's expression bits (whatever slot they named).
    ///
    /// # Panics
    ///
    /// For a slot of 3 or more.
    #[doc(alias = "suexpression_entrypoint_8")]
    pub fn release_expression(&mut self, slot: usize) {
        if self.local_data(slot).is_some() {
            self.resize_local_data(slot, 0);
        }
        self.components.set_expression_slot(None);
    }
}

/// Where the head of a model is, in the world: for a model without a row, the
/// middle of its height ([`model_centre`]); for a row with a head point and
/// an actor that was drawn in this frame, that point of the marker's point
/// buffer; else the actor's position, raised by the row's head height times
/// the actor's scale. The actor is the one the marker belongs to.
///
/// # Panics
///
/// For a drawn actor whose row has a head point but whose marker has no point
/// buffer (the original reads through NULL), for a point past the buffer
/// ([`bt_render::model::points::ModelPoints::get`]), and as [`model_centre`].
#[doc(alias = "suexpression_entrypoint_2")]
pub fn head_position<W>(world: &mut W, model: u8, marker: MarkerId) -> Vec3
where
    W: ActorWorld + ExpressionWorld + ModelWorld + EngineWorld,
{
    let row = world
        .expression_tables()
        .models
        .get(i32::from(model))
        .copied();
    let actor = world.actors().of_marker(world.markers(), marker);
    let Some(row) = row else {
        return model_centre(world, actor);
    };
    if row.head_point != 0 && world.actors().get(actor).activity.drawn_this_frame() {
        let points = world
            .markers()
            .get(marker)
            .points
            .expect("expression head position: the drawn actor has no point buffer");
        return world.model_points(points).get(i32::from(row.head_point));
    }
    let this = world.actors().get(actor);
    Vec3 {
        x: this.position.x,
        y: this.position.y + f32::from(row.head_height) * this.scale,
        z: this.position.z,
    }
}

/// The actor's expression block.
///
/// # Panics
///
/// If the actor has no expression (a kind that updates one has made it).
fn expression_of<W: ActorWorld>(world: &mut W, actor: ActorIndex) -> ExpressionBlock<'_> {
    world
        .actors_mut()
        .get_mut(actor)
        .expression()
        .expect("an actor that updates its expression has an expression")
}

/// One frame of the actor's expression: the joint part eases (it follows the
/// dialog while the block does), the morph part follows the dialog's speaker,
/// and, if the head is allowed to turn (any look field is not 0), the look-at
/// runs: towards `target` if one is given; else towards the player's head if
/// a player is sensed, the look is not paused and the player is within the
/// range (a range of 0 is no limit); else the turn decays. A look pause of
/// exactly 1 ends with this frame (it is cleared). At the end the block
/// follows the dialog again.
///
/// # Panics
///
/// If the actor has no expression, no marker, or no joint or morph part where
/// the header names one, and as the functions it calls.
#[doc(alias = "suexpression_entrypoint_10")]
pub fn update_expression<W>(world: &mut W, actor: ActorIndex, target: Option<&Vec3>)
where
    W: ActorWorld + ExpressionWorld + ModelWorld + EngineWorld + DialogWorld + PlayerWorld,
{
    let (has_joint, has_morph, looking) = {
        let block = expression_of(world, actor);
        (
            block.joint_offset() != 0,
            block.morph_offset() != 0,
            block.is_looking(),
        )
    };
    if has_joint {
        update_joint(world, actor);
    }
    if has_morph {
        update_morph(world, actor);
    }
    if looking {
        if let Some(target) = target {
            look_at(world, actor, target);
        } else if world.framework().player_sense.present() != 0
            && expression_of(world, actor).look_pause() == 0
        {
            let player = world.main_player_anchor(AnchorId(5));
            let position = world.actors().get(actor).position;
            let range = i32::from(expression_of(world, actor).range());
            if range == 0 || distance_squared(&position, &player) < (range * range) as f32 {
                look_at(world, actor, &player);
            } else {
                expression_of(world, actor).decay_look();
            }
        } else {
            expression_of(world, actor).decay_look();
        }
        let mut block = expression_of(world, actor);
        if block.look_pause() == 1 {
            block.set_look_pause(0);
        }
    }
    expression_of(world, actor).set_follows_dialog(true);
}

/// The joint part's frame: asks the dialog (only when the block follows it:
/// the speaker, and when it is this part's, the expression and whether a line
/// started), then eases ([`joint::JointBlock::ease`]).
fn update_joint<W>(world: &mut W, actor: ActorIndex)
where
    W: ActorWorld + ExpressionWorld + EngineWorld + DialogWorld,
{
    let mut block = expression_of(world, actor);
    let follows = block.follows_dialog();
    let joint = block.joint().expect("the header names a joint part");
    let (id, index) = (joint.id(), joint.preset());
    let request = if follows && world.dialog_speaker() == i32::from(id) {
        Some(DialogRequest {
            expression: world.dialog_expression(),
            line_started: world.dialog_line_started(),
        })
    } else {
        None
    };
    let delta = world.frame_time().delta();
    let preset = joint::preset_of(world.expression_tables(), index).clone();
    expression_of(world, actor)
        .joint()
        .expect("the header names a joint part")
        .ease(&preset, request, delta);
}

/// The morph part's frame: asks the dialog for the speaker and, when it is
/// this part's, for the expression and whether a line started, then updates
/// ([`morph::MorphBlock::update`]).
fn update_morph<W>(world: &mut W, actor: ActorIndex)
where
    W: ActorWorld + ExpressionWorld + EngineWorld + DialogWorld,
{
    let mut block = expression_of(world, actor);
    let morph = block.morph().expect("the header names a morph part");
    let (id, index) = (morph.id(), morph.preset());
    let request = if world.dialog_speaker() == i32::from(id) {
        Some(DialogRequest {
            expression: world.dialog_expression(),
            line_started: world.dialog_line_started(),
        })
    } else {
        None
    };
    let delta = world.frame_time().delta();
    let preset = morph::preset_of(world.expression_tables(), index).clone();
    expression_of(world, actor)
        .morph()
        .expect("the header names a morph part")
        .update(&preset, request, delta);
}

/// One step of the look-at of the actor's expression towards a point
/// (`suexpression_entrypoint_15`): the head's position ([`head_position`]) and
/// the angles the actor's marker faces (its rotation's pitch and yaw), then
/// [`ExpressionBlock::look_towards`].
///
/// # Panics
///
/// If the actor has no expression or no marker, and as [`head_position`] and
/// [`ExpressionBlock::look_towards`].
#[doc(alias = "suexpression_entrypoint_15")]
pub fn look_at<W>(world: &mut W, actor: ActorIndex, target: &Vec3)
where
    W: ActorWorld + ExpressionWorld + ModelWorld + EngineWorld,
{
    let model = expression_of(world, actor).model();
    let marker = world
        .actors()
        .get(actor)
        .marker
        .expect("the actor has a marker");
    // The rotation is (pitch, yaw, roll) in whole degrees.
    let [pitch, yaw, _] = world.markers().get(marker).packed.rotation();
    let head = head_position(world, model, marker);
    expression_of(world, actor).look_towards(&head, target, yaw as f32, pitch as f32);
}

/// Applies the look-at of the actor's expression as bone overrides: makes
/// (or finds) the list of bone overrides of the actor's bone matrices, with
/// the capacity the model table gives, applies the joint pose, and, if the
/// head is turned, adds two rotation overrides, on the bones 0x12 and 1, by
/// the head's and the neck's shares of the pitch and the yaw (the angles in
/// percent, the pitch negated). Nothing happens without a list.
///
/// # Panics
///
/// If the actor has no expression or no marker, and as
/// [`joint::apply_joint_pose`].
#[doc(alias = "suexpression_entrypoint_19")]
pub fn apply_look_at<W>(world: &mut W, actor: ActorIndex)
where
    W: ActorWorld + ExpressionWorld + ModelRenderWorld,
{
    let (model, joint_offset, looking, yaw, pitch, shares) = {
        let block = world
            .actors_mut()
            .get_mut(actor)
            .expression()
            .expect("an actor that applies its look-at has an expression");
        (
            block.model(),
            block.joint_offset(),
            block.is_looking(),
            block.look_yaw(),
            block.look_pitch(),
            block.head_shares(),
        )
    };
    let capacity = world.expression_tables().models.override_capacity(model);
    let marker = world
        .actors()
        .get(actor)
        .marker
        .expect("the actor has a marker");
    let Some(overrides) = bone_overrides_of(world, marker, capacity) else {
        return;
    };
    if joint_offset != 0 {
        joint::apply_joint_pose(world, actor);
    }
    if looking {
        let (yaw_share, pitch_share) = (i32::from(shares.0), i32::from(shares.1));
        let (yaw, pitch) = (i32::from(yaw), i32::from(pitch));
        let head = Vec3 {
            x: ((-pitch * pitch_share) as f32) * 0.01,
            y: ((yaw * yaw_share) as f32) * 0.01,
            z: 0.0,
        };
        world.add_bone_override(Some(overrides), OverrideKind::Rotation, 0x12, 1.0, head);
        let neck = Vec3 {
            x: ((-pitch * (100 - pitch_share)) as f32) * 0.01,
            y: ((yaw * (100 - yaw_share)) as f32) * 0.01,
            z: 0.0,
        };
        world.add_bone_override(Some(overrides), OverrideKind::Rotation, 1, 1.0, neck);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::framework::local::KindBlock;

    fn table() -> ExpressionModels {
        ExpressionModels(
            (0..ExpressionModels::MODEL_COUNT as i16)
                .map(|i| ExpressionModel {
                    head_height: i,
                    head_point: -i,
                    override_capacity: i as u8,
                })
                .collect(),
        )
    }

    #[test]
    fn a_model_has_a_row_between_c_and_d1() {
        let models = table();
        assert_eq!(models.get(0xB), None);
        assert_eq!(models.get(0xC).map(|row| row.head_height), Some(0));
        assert_eq!(
            models.get(0xC + 0xC5).map(|row| row.head_height),
            Some(0xC5)
        );
        assert_eq!(models.get(0xC + 0xC6), None);
        assert_eq!(models.get(0xD2), None);
        assert_eq!(models.get(-1), None);
        assert_eq!(models.get(i32::MIN), None);
        assert_eq!(models.get(i32::MAX), None);
    }

    #[test]
    fn the_expression_is_the_block_of_the_slot() {
        let mut actor = Actor::default();
        assert!(actor.expression().is_none());
        actor.local_data[1] = KindBlock::raw(&[1, 2, 3, 4]);
        actor.components.set_expression_slot(Some(1));
        assert_eq!(
            actor.expression().map(|block| block.bytes().to_vec()),
            Some(vec![1, 2, 3, 4])
        );
        // A slot without a block.
        actor.components.set_expression_slot(Some(2));
        assert!(actor.expression().is_none());
        // The slot is stored plus one in two bits: the value 3 is slot 2.
        actor.local_data[2] = KindBlock::raw(&[9]);
        assert!(actor.expression().is_some());
    }
}

#[cfg(test)]
mod k1_tests {
    use super::*;

    #[test]
    fn the_override_capacity_is_the_rows_fifth_byte_and_0_without_a_row() {
        let mut models = ExpressionModels(vec![ExpressionModel::default(); 0xC6]);
        models.0[3].override_capacity = 7;
        assert_eq!(models.override_capacity(0xC + 3), 7);
        assert_eq!(models.override_capacity(0xB), 0);
        assert_eq!(models.override_capacity(0xFF), 0);
    }

    #[test]
    fn any_one_of_the_four_look_fields_makes_the_head_turn() {
        for at in [4, 6, 8, 0xA] {
            let mut bytes = vec![0u8; 0x14];
            let mut block = ExpressionBlock::new(&mut bytes);
            assert!(!block.is_looking());
            block.bytes_mut()[at + 1] = 1;
            assert!(block.is_looking(), "the field at +{at:#x}");
        }
        let mut bytes = vec![0u8; 0x14];
        bytes[4..12].copy_from_slice(&[0, 1, 0, 2, 0, 3, 0, 4]);
        let block = ExpressionBlock::new(&mut bytes);
        assert_eq!(
            (
                block.look_yaw(),
                block.yaw_limit(),
                block.look_pitch(),
                block.pitch_limit()
            ),
            (1, 2, 3, 4)
        );
    }

    #[test]
    fn the_header_is_read_big_endian_and_the_parts_start_at_their_offsets() {
        let mut bytes = vec![0u8; 0x60];
        bytes[0..2].copy_from_slice(&0x20i16.to_be_bytes());
        bytes[2..4].copy_from_slice(&0x40i16.to_be_bytes());
        bytes[4..6].copy_from_slice(&(-3i16).to_be_bytes());
        bytes[8..10].copy_from_slice(&7i16.to_be_bytes());
        bytes[0xD] = 0xC5;
        bytes[0x10] = 30;
        bytes[0x11] = 60;
        bytes[0x20 + 8] = 50;
        bytes[0x40 + 6] = 2;
        let mut block = ExpressionBlock::new(&mut bytes);
        assert_eq!((block.look_yaw(), block.look_pitch()), (-3, 7));
        assert_eq!(block.model(), 0xC5);
        assert_eq!(block.head_shares(), (30, 60));
        assert!(block.is_looking());
        assert_eq!(block.joint().map(|joint| joint.intensity()), Some(50));
        assert_eq!(block.morph().map(|morph| morph.enabled()), Some(2));
        let mut empty = vec![0u8; 0x14];
        let mut block = ExpressionBlock::new(&mut empty);
        assert!(block.joint().is_none() && block.morph().is_none());
        assert!(!block.is_looking());
    }
}

#[cfg(test)]
mod rest_tests {
    use super::joint::{JointBlock, JointPreset};
    use super::morph::{MorphPreset, MorphRow};
    use super::*;
    use crate::actors::framework::array::Actors;
    use crate::actors::framework::kind::{ActorId, ActorInfo, KindRef};
    use crate::actors::framework::world::Framework;
    use bt_core::time::FrameTime;
    use std::panic::{AssertUnwindSafe, catch_unwind};

    pub(super) fn tables() -> ExpressionTables {
        ExpressionTables {
            models: ExpressionModels::default(),
            joints: vec![
                JointPreset {
                    bones: Vec::new(),
                    rows: vec![[100, 0, 0, 0], [0, 100, 0, 0]],
                    id: 7,
                    default_row: 0,
                    weight_count: 2,
                },
                JointPreset {
                    bones: Vec::new(),
                    rows: vec![[50, 50, 0, 0]],
                    id: 9,
                    default_row: 0,
                    weight_count: 1,
                },
            ],
            morphs: vec![MorphPreset {
                rows: vec![
                    MorphRow {
                        key: 0,
                        targets: [-1.0; 4],
                        holds: [0.0; 4],
                    },
                    MorphRow {
                        key: 2,
                        targets: [0.5, -1.0, 0.0, 0.0],
                        holds: [1.0; 4],
                    },
                ],
                id: 7,
                weight_count: 2,
                transforms_vertices: false,
            }],
        }
    }

    fn header(bytes: &mut Vec<u8>) -> ExpressionBlock<'_> {
        bytes.resize(ExpressionBlock::HEADER_SIZE, 0);
        ExpressionBlock::new(bytes)
    }

    #[test]
    fn the_header_fields_lie_at_their_offsets_big_endian() {
        let mut bytes = Vec::new();
        let mut block = header(&mut bytes);
        block.set_joint_offset(0x102);
        block.set_morph_offset(-2);
        block.set_look_yaw(3);
        block.set_yaw_limit(4);
        block.set_look_pitch(-5);
        block.set_pitch_limit(6);
        block.set_model(0x1C5);
        block.set_range(0x1_0007);
        block.set_yaw_share(8);
        block.set_pitch_share(9);
        block.set_follows_dialog(true);
        block.set_look_pause(0x102);
        assert_eq!(&bytes[..4], &[1, 2, 0xFF, 0xFE]);
        assert_eq!(&bytes[4..8], &[0, 3, 0, 4]);
        assert_eq!(&bytes[8..0xC], &[0xFF, 0xFB, 0, 6]);
        assert_eq!(&bytes[0xC..0x10], &[1, 0xC5, 0, 7]);
        assert_eq!(&bytes[0x10..], &[8, 9, 1, 2]);
        let block = ExpressionBlock::new(&mut bytes);
        assert_eq!(block.range(), 7);
        assert_eq!(block.look_pause(), 2);
        assert!(block.follows_dialog());
        assert_eq!(block.look_angles(), (3.0, -5.0));
    }

    #[test]
    fn the_layout_rounds_each_part_up_to_four() {
        let tables = tables();
        // Joint preset 0 has two weights (0x22), morph preset 0 two (0x18).
        assert_eq!(
            tables.layout(7),
            ExpressionLayout {
                header: 0x14,
                morph: 0x18,
                joint: 0x24
            }
        );
        // Joint preset 1 has one weight (0x21); no morph preset has the id 9.
        assert_eq!(
            tables.layout(9),
            ExpressionLayout {
                header: 0x14,
                morph: 0,
                joint: 0x24
            }
        );
        assert_eq!(tables.layout(8).morph + tables.layout(8).joint, 0);
        assert_eq!(tables.joint_size(7), 0x22);
        assert_eq!(tables.morph_size(7), 0x18);
        assert_eq!(tables.joint_preset_of(9), Some(1));
        assert_eq!(tables.morph_preset_of(9), None);
        // The id is compared as an `s32` with the preset's `s16`.
        assert_eq!(tables.joint_preset_of(0x1_0007), None);
    }

    #[test]
    fn a_preset_search_finds_the_first_match_of_a_signed_id() {
        let mut tables = tables();
        tables.joints[1].id = 7;
        tables.joints.push(JointPreset {
            id: -3,
            ..tables.joints[0].clone()
        });
        tables.morphs.push(MorphPreset {
            id: 7,
            ..tables.morphs[0].clone()
        });
        tables.morphs.push(MorphPreset {
            id: -3,
            ..tables.morphs[0].clone()
        });
        assert_eq!(tables.joint_preset_of(7), Some(0));
        assert_eq!(tables.joint_preset_of(-3), Some(2));
        assert_eq!(tables.joint_preset_of(0xFFFD), None);
        assert_eq!(tables.morph_preset_of(7), Some(0));
        assert_eq!(tables.morph_preset_of(-3), Some(2));
        assert_eq!(tables.morph_preset_of(0xFFFD), None);
    }

    #[test]
    fn acquiring_lays_the_block_out_and_stores_the_slot_plus_one() {
        let tables = tables();
        let mut actor = Actor::default();
        actor.acquire_expression(&tables, 1, 7);
        let layout = tables.layout(7);
        let bytes = actor.local_data(1).unwrap().to_vec();
        assert_eq!(bytes.len(), layout.header + layout.morph + layout.joint);
        // The morph part follows the header, the joint part the morph part.
        assert_eq!(i16::from_be_bytes([bytes[2], bytes[3]]), 0x14);
        assert_eq!(i16::from_be_bytes([bytes[0], bytes[1]]), 0x14 + 0x18);
        // The header's defaults and the parts' set-up.
        assert_eq!(&bytes[0x10..0x14], &[75, 75, 1, 0]);
        assert_eq!(i16::from_be_bytes([bytes[0xC], bytes[0xD]]), 7);
        assert_eq!(i16::from_be_bytes([bytes[0x14], bytes[0x15]]), 7);
        assert_eq!(bytes[0x14 + 5], 0);
        assert_eq!(bytes[0x14 + 6], 1);
        assert_eq!(actor.components.expression_slot(), Some(1));
        assert!(actor.expression().is_some());
        actor.release_expression(1);
        assert!(actor.local_data(1).is_none());
        assert_eq!(actor.components.expression_slot(), None);
        // Releasing a slot without a block still clears the bits.
        actor.components.set_expression_slot(Some(2));
        actor.release_expression(0);
        assert_eq!(actor.components.expression_slot(), None);
    }

    #[test]
    fn a_model_without_presets_gets_the_header_only() {
        let tables = tables();
        let mut actor = Actor::default();
        actor.acquire_expression(&tables, 0, 100);
        let bytes = actor.local_data(0).unwrap();
        assert_eq!(bytes.len(), 0x14);
        assert_eq!(&bytes[..4], &[0, 0, 0, 0]);
    }

    #[test]
    #[should_panic(expected = "index out of bounds")]
    fn a_fourth_slot_is_no_slot() {
        // The original writes past the three handles; the slots the kinds
        // pass are 0 to 2.
        Actor::default().acquire_expression(&tables(), 3, 7);
    }

    #[test]
    fn setting_presets_reaches_both_parts_and_leaves_the_rest() {
        let tables = tables();
        let mut actor = Actor::default();
        actor.acquire_expression(&tables, 0, 7);
        let before = actor.local_data(0).unwrap().to_vec();
        let mut block = actor.expression().unwrap();
        block.set_presets(&tables, 9);
        block.set_morph_enabled(0xFE);
        let after = actor.local_data(0).unwrap().to_vec();
        // The morph part: id 9, no preset (-1); enabled 0xFE.
        assert_eq!(&after[0x14..0x18], &[0, 9, 0xFF, 0xFF]);
        assert_eq!(after[0x14 + 6], 0xFE);
        // The joint part: id 9, preset 1.
        assert_eq!(&after[0x2C + 4..0x2C + 8], &[0, 9, 0, 1]);
        // Nothing else changed.
        let changed: Vec<usize> = (0..after.len())
            .filter(|&i| after[i] != before[i])
            .collect();
        assert!(
            changed
                .iter()
                .all(|i| matches!(i, 0x15 | 0x16 | 0x17 | 0x1A | 0x30 | 0x31 | 0x33)),
            "{changed:x?}"
        );
        // Without parts the setters do nothing.
        let mut bytes = Vec::new();
        let mut block = header(&mut bytes);
        block.set_presets(&tables, 9);
        block.set_morph_enabled(3);
        assert_eq!(bytes, [0; 0x14]);
    }

    #[test]
    fn both_limits_are_converted_before_the_first_is_stored() {
        let mut bytes = Vec::new();
        let mut block = header(&mut bytes);
        block.set_look_limits(70000.5, -3.9);
        assert_eq!((block.yaw_limit(), block.pitch_limit()), (4464, -3));
        let stopped = catch_unwind(AssertUnwindSafe(|| {
            ExpressionBlock::new(&mut bytes).set_look_limits(5.0, f32::NAN);
        }));
        assert!(stopped.is_err());
        // The yaw limit was not stored (the original converts both first).
        let block = ExpressionBlock::new(&mut bytes);
        assert_eq!((block.yaw_limit(), block.pitch_limit()), (4464, -3));
    }

    #[test]
    fn the_head_shares_are_stored_one_after_the_other() {
        let mut bytes = Vec::new();
        let mut block = header(&mut bytes);
        block.set_head_shares(0.5, 0.25);
        assert_eq!(block.head_shares(), (50, 25));
        // 1.5 * 100 = 150 and a negative share wraps to its low byte.
        block.set_head_shares(1.5, -0.01);
        assert_eq!(block.head_shares(), (150, 0xFF));
        // The first share is stored when the second conversion stops.
        let stopped = catch_unwind(AssertUnwindSafe(|| {
            ExpressionBlock::new(&mut bytes).set_head_shares(0.75, 1.0e10);
        }));
        assert!(stopped.is_err());
        assert_eq!(ExpressionBlock::new(&mut bytes).head_shares(), (75, 0xFF));
    }

    #[test]
    fn the_look_decays_by_three_percent_towards_zero() {
        let mut bytes = Vec::new();
        let mut block = header(&mut bytes);
        block.set_look_yaw(100);
        block.set_look_pitch(-100);
        block.decay_look();
        assert_eq!(block.look_angles(), (97.0, -97.0));
        block.set_look_yaw(1);
        block.set_look_pitch(-1);
        block.decay_look();
        assert_eq!(block.look_angles(), (0.0, 0.0));
    }

    #[test]
    fn a_look_step_eases_a_tenth_of_the_way_and_respects_the_limits() {
        let mut bytes = Vec::new();
        let mut block = header(&mut bytes);
        block.set_yaw_limit(120);
        block.set_pitch_limit(30);
        let head = Vec3::ZERO;
        // The target is 90 degrees to the side: a tenth of the way is 9.
        let target = Vec3 {
            x: 100.0,
            y: 0.0,
            z: 0.0,
        };
        block.look_towards(&head, &target, 0.0, 0.0);
        assert_eq!(block.look_angles(), (9.0, 0.0));
        // A limit of 0 allows no easing, and the decay applies only beyond
        // 1.5 times the limit (also with limit 0: any angle is beyond 0).
        block.set_yaw_limit(0);
        block.set_look_yaw(0);
        block.look_towards(&head, &target, 0.0, 0.0);
        assert_eq!(block.look_angles(), (0.0, 0.0));
        // The offset stops at the target's angle minus nothing: at 90 it
        // eases while below, never past.
        block.set_yaw_limit(120);
        block.set_look_yaw(89);
        block.look_towards(&head, &target, 0.0, 0.0);
        assert_eq!(block.look_angles().0, 89.0);
    }

    #[test]
    fn the_offset_beyond_one_and_a_half_times_the_limit_decays() {
        let mut bytes = Vec::new();
        let mut block = header(&mut bytes);
        // A limit of 30 and a target at 90 degrees: 90 >= 1.5 * 30, so the
        // offsets decay (nothing eases: 90 is outside the limit).
        block.set_yaw_limit(30);
        block.set_look_yaw(20);
        block.set_look_pitch(10);
        let target = Vec3 {
            x: 100.0,
            y: 0.0,
            z: 0.0,
        };
        block.look_towards(&Vec3::ZERO, &target, 0.0, 0.0);
        assert_eq!(block.look_angles(), (19.0, 9.0));
    }

    /// A world that answers the dialog with fixed values and logs the calls.
    struct Dialog {
        framework: Framework,
        tables: ExpressionTables,
        speaker: i32,
        expression: i32,
        line_started: bool,
        time: FrameTime,
        log: Vec<&'static str>,
    }

    impl ActorWorld for Dialog {
        fn framework(&self) -> &Framework {
            &self.framework
        }
        fn framework_mut(&mut self) -> &mut Framework {
            &mut self.framework
        }
        fn kind_info(&mut self, _: KindRef) -> &ActorInfo<Self> {
            unreachable!("the update asks no kind")
        }
        fn kind_of(&mut self, _: ActorId) -> Option<KindRef> {
            unreachable!("the update asks no kind")
        }
    }

    impl ExpressionWorld for Dialog {
        fn expression_tables(&self) -> &ExpressionTables {
            &self.tables
        }
    }

    impl DialogWorld for Dialog {
        k0d_dialog_world_stubs!("the K0-D additions");
        fn start_dialog(
            &mut self,
            _: crate::subsystems::dialog::DialogId,
            _: u32,
            _: Option<&Vec3>,
            _: Option<MarkerId>,
            _: crate::subsystems::dialog::DialogHooks<Self>,
            _: i16,
        ) -> u32 {
            unreachable!("the update starts no dialog")
        }
        fn dialog_active(&mut self) -> bool {
            unreachable!("the update does not ask whether a dialog runs")
        }
        fn dialog_speaker(&mut self) -> i32 {
            self.log.push("speaker");
            self.speaker
        }
        fn dialog_expression(&mut self) -> i32 {
            self.log.push("expression");
            self.expression
        }
        fn dialog_line_started(&mut self) -> bool {
            self.log.push("line");
            self.line_started
        }
    }

    impl EngineWorld for Dialog {
        fn actor_lighting(&self) -> &bt_render::model::actor_lighting::ActorLighting {
            unreachable!("the update lights nothing")
        }
        fn actor_lighting_mut(&mut self) -> &mut bt_render::model::actor_lighting::ActorLighting {
            unreachable!("the update lights nothing")
        }
        fn rng_mut(&mut self) -> &mut bt_core::math::rng::Rng {
            unreachable!("the update draws no random number")
        }
        fn timed_calls_mut(&mut self) -> &mut bt_core::time::TimedQueue<Self> {
            unreachable!("the update schedules nothing")
        }
        fn frame_time(&self) -> &FrameTime {
            &self.time
        }
        fn frame_counter(&self) -> &bt_core::time::FrameCounter {
            unreachable!("the update does not count frames")
        }
        fn matrix_stack_mut(&mut self) -> &mut bt_core::math::matrix_stack::MatrixStack {
            unreachable!("the update does not draw")
        }
        fn pose_cache_mut(&mut self) -> &mut bt_render::animation::pose_cache::PoseCache {
            unreachable!("the update poses nothing")
        }
        fn animation_settings(&self) -> &bt_assets::anim::AnimationSettings {
            unreachable!("the update animates nothing")
        }
        fn model_points(
            &self,
            _: bt_render::model::settings::ModelPointsHandle,
        ) -> &bt_render::model::points::ModelPoints {
            unreachable!("the update reads no point")
        }
        fn add_model_points(
            &mut self,
            _: bt_render::model::points::ModelPoints,
        ) -> bt_render::model::settings::ModelPointsHandle {
            unreachable!("the update makes no point buffer")
        }
        fn remove_model_points(
            &mut self,
            _: bt_render::model::settings::ModelPointsHandle,
        ) -> bt_render::model::points::ModelPoints {
            unreachable!("the update frees no point buffer")
        }
        fn input(&self) -> &bt_input::controller::InputState {
            unreachable!("the update reads no pad")
        }
        fn rumble_mut(&mut self) -> &mut bt_input::controller::Rumble {
            unreachable!("the update rumbles nothing")
        }

        #[allow(unused_variables)]
        fn frame_throttle_mut(&mut self) -> &mut bt_core::time::FrameThrottle {
            unreachable!("EngineWorld::frame_throttle_mut is not called by this test world")
        }
        #[allow(unused_variables)]
        fn frame_pacing_mut(&mut self) -> &mut bt_core::time::FramePacing {
            unreachable!("EngineWorld::frame_pacing_mut is not called by this test world")
        }
        #[allow(unused_variables)]
        fn age_pose_buffers(&mut self) {
            unreachable!("EngineWorld::age_pose_buffers is not called by this test world")
        }
        #[allow(unused_variables)]
        fn release_pose_buffers(&mut self) {
            unreachable!("EngineWorld::release_pose_buffers is not called by this test world")
        }
    }

    fn dialog_world(speaker: i32, expression: i32, follows: bool) -> Dialog {
        let tables = tables();
        let mut actor = Actor::default();
        actor.acquire_expression(&tables, 0, 7);
        actor.expression().unwrap().set_follows_dialog(follows);
        Dialog {
            framework: Framework {
                actors: Actors::from_actors(vec![actor]),
                ..Framework::default()
            },
            tables,
            speaker,
            expression,
            line_started: true,
            time: FrameTime::from_parts(0.25, 0),
            log: Vec::new(),
        }
    }

    #[test]
    fn the_joint_part_asks_the_dialog_in_the_originals_order_and_only_for_its_speaker() {
        let mut world = dialog_world(7, 2, true);
        update_joint(&mut world, ActorIndex(0));
        assert_eq!(world.log, ["speaker", "expression", "line"]);
        // The speaker is another model: the other two are not asked.
        let mut world = dialog_world(8, 2, true);
        update_joint(&mut world, ActorIndex(0));
        assert_eq!(world.log, ["speaker"]);
        // A block that does not follow the dialog does not even ask the speaker.
        let mut world = dialog_world(7, 2, false);
        update_joint(&mut world, ActorIndex(0));
        assert!(world.log.is_empty());
    }

    #[test]
    fn the_joint_part_eases_as_the_dialog_asks() {
        let mut world = dialog_world(7, 2, true);
        update_joint(&mut world, ActorIndex(0));
        let mut block = world
            .framework
            .actors
            .get_mut(ActorIndex(0))
            .expression()
            .unwrap();
        let joint = block.joint().unwrap();
        // A line started: the timer holds 0.05 less the frame's 0.25 (below
        // 0), so the next frame takes the default row; the intensity rose by
        // a fifth of the way to 100.
        assert_eq!(joint.timer(), 0.05 - 0.25);
        assert_eq!(joint.intensity(), 20);
    }

    #[test]
    fn the_morph_part_asks_for_the_speaker_every_frame() {
        let mut world = dialog_world(7, 1, false);
        update_morph(&mut world, ActorIndex(0));
        assert_eq!(world.log, ["speaker", "expression", "line"]);
        let mut world = dialog_world(8, 1, false);
        update_morph(&mut world, ActorIndex(0));
        assert_eq!(world.log, ["speaker"]);
    }

    #[test]
    fn a_new_joint_part_takes_its_value_bytes_from_the_default_row() {
        let tables = tables();
        let mut bytes = vec![0u8; 0x24];
        let mut joint = JointBlock::new(&mut bytes);
        joint.init(&tables, 7);
        assert_eq!(joint.value(0), 100);
        assert_eq!(joint.value(1), 0);
    }
}
