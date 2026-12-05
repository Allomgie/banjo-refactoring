//! `subsystems::cutscene::intro::character` (TU `ch/intro/char.c`, overlay `chintrochar`): the data-driven
//! character actor of the story cutscenes (the intro, the drill, Jingaling, Bottles and others). One table of
//! 32-byte **rows**, chosen by the actor's instance number (50 to 136), gives the model and its animation, the cue
//! character ([`super::anim_cues`]), the expression set, the kit's, the draw's and the character's **options**, a
//! fade colour, a draw value and the shadow's size. The set-up applies the row; every frame the character follows
//! its path, scrolls the two vertex groups of its **treads** by the distance moved, registers its cues when its
//! animation changes, runs its event list, blinks, updates its expression, keeps the fade's visibility bit and
//! draws a shadow. Its messages place the model points, the wheels' mesh offsets, the draw's preparation, the
//! footsteps and the spawn of the two **tread props**; the draw is a billboard or the model, with captions on top.
//!
//! # What is ported
//!
//! The 23 functions of the TU (`l2/character.md` C76 to C98): the set-up ([`set_up_expression`],
//! [`apply_row_flags`], [`attach_model_points`], [`load_captions`], [`set_up_character`]), the first update, the
//! removal, the registration of the animation's cues ([`register_character_cues`] with the script table
//! [`character_cue_script`]), the footsteps, the update, the wheels, the draw and its preparation, the message
//! hook, the descriptor and the treads (init, place, update, scroll, the vertex shift).
//!
//! # State
//!
//! The actor's block 2 (0x10C bytes) is [`IntroCharacterState`] (T26): the world holds it per actor
//! ([`CharacterActor::character_state`]); a handle of the original (the event list, the two blinks, the second
//! expression) is an `Option`. Block 0 is unit 2's `AnimSlots`, block 1 is the expression's.
//!
//! # Equivalence decisions
//!
//! - **The row** is ROM data read through [`CharacterTables::character_row`]; an instance number outside 50 to 136
//!   panics ([`character_row`], "intro character row outside the table": the original reads other data; glitch
//!   candidate, the placements all lie inside).
//! - **The cue script** of an animation is a static [`super::anim_cues::CueScript`] run by [`run_cue_script`] (a delay is the step
//!   [`super::anim_cues::CueStep::Delay`]); the arrays of times are [`super::anim_cues::RomTimes`] read through the world.
//! - **The callees** are narrow traits with one method per original callee; math leaves of `bt_core` (vector and
//!   angle functions) are called directly.
//! - **The tread scroll** is stored, then converted twice (the wrap test and the offset), as the original does.
//! - **The options** the plan numbers 0x20000 for the wheels' mesh offsets: the original tests bit 16 (0x10000)
//!   there; the port follows the code ([`CharacterOptions::WHEELS`]).

use super::anim_cues::{CueCharacter, CueTables, run_cue_script};
use super::cue_drivers::CuePoints;
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::kind::ActorInfo;
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::messages::Message;
use crate::subsystems::camera::CameraRef;
use crate::subsystems::cutscene::CutsceneState;
use crate::subsystems::cutscene::anim_seq::AnimSequence;
use bt_audio::sfx::footsteps::FootstepSound;
use bt_core::math::angle;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec3::{self, Vec3};
use bt_render::gfx::display_list::DisplayList;

/// The first instance number of the character table.
pub const FIRST_INSTANCE: u32 = 50;
/// The last instance number of the character table.
pub const LAST_INSTANCE: u32 = 136;
/// The number of rows of the character table (`D_80804790_chintrochar`, 2784 bytes).
pub const ROW_COUNT: usize = 87;
/// The text bank of the captions.
pub const CAPTION_BANK: i32 = 0x186C;
/// The size of a caption's buffer.
pub const CAPTION_SIZE: usize = 0x40;
/// The wrap of a tread's scroll.
const SCROLL_WRAP: i32 = 8192;

/// The instance number whose captions are two lines (row 12 of the table).
const TWO_LINE_INSTANCE: u32 = 62;
/// The instance number whose captions are three lines (row 3 of the table).
const THREE_LINE_INSTANCE: u32 = 53;

/// T24. The options of a character row: the bits the code tests.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CharacterOptions(pub u32);

impl CharacterOptions {
    /// Blink A (the first blinker).
    pub const BLINK: u32 = 0x1;
    /// The draw is not the plain model (a billboard or the camera-relative model).
    pub const SPECIAL_DRAW: u32 = 0x2;
    /// The camera-relative model keeps the actor's rotation out (the model is drawn with the zero rotation).
    pub const NO_YAW: u32 = 0x4;
    /// Light mode 0.
    pub const LIGHT_MODE_0: u32 = 0x8;
    /// Light mode 2.
    pub const LIGHT_MODE_2: u32 = 0x10;
    /// Light mode 3.
    pub const LIGHT_MODE_3: u32 = 0x20;
    /// The character has an expression.
    pub const EXPRESSION: u32 = 0x40;
    /// The rotation about x is zeroed every frame.
    pub const FLAT: u32 = 0x100;
    /// The draw value is applied.
    pub const DRAW_VALUE: u32 = 0x200;
    /// Blink B, variant 1.
    pub const BLINK_B_1: u32 = 0x400;
    /// Captions.
    pub const CAPTIONS: u32 = 0x1000;
    /// A second expression.
    pub const SECOND_EXPRESSION: u32 = 0x2000;
    /// Blink B, variant 2.
    pub const BLINK_B_2: u32 = 0x4000;
    /// The special draw is a billboard.
    pub const BILLBOARD: u32 = 0x8000;
    /// The wheels: the tread poses and the mesh offsets (bit 16).
    pub const WHEELS: u32 = 0x10000;
    /// Two tread props.
    pub const TREAD_PROPS: u32 = 0x20000;
    /// The expression looks at the camera.
    pub const LOOK_AT_CAMERA: u32 = 0x40000;
    /// The progress flag 0xD drives the animation slot 0xD.
    pub const PROGRESS_SLOT: u32 = 0x80000;

    /// Whether every bit of `mask` is set (the mask is one bit in every use).
    pub fn has(self, mask: u32) -> bool {
        self.0 & mask != 0
    }
}

/// T23. A row of the character table (32 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CharacterRow {
    /// +0: the model.
    pub model: u16,
    /// +2: the animation.
    pub animation: u16,
    /// +4: the cue character (0 is none).
    pub cue_character: i16,
    /// +6: the expression set.
    pub expression: i16,
    /// +8: the kit's flags (the top two bits are unread).
    pub kit: u32,
    /// +0xC: the draw's flags (the top two bits are unread).
    pub draw: u32,
    /// +0x10: the options.
    pub options: CharacterOptions,
    /// +0x14: the fade colour.
    pub fade: [u8; 3],
    /// +0x18: the draw value.
    pub draw_value: f32,
    /// +0x1C: the shadow's size.
    pub shadow_size: f32,
}

/// The kit's and the draw's flags the code reads (the two top bits are masked off before every test).
const FLAG_MASK: u32 = 0x3FFF_FFFF;

/// T25. A pose of a tread: a point and a yaw.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TreadPose {
    /// The point.
    pub position: Vec3,
    /// The yaw.
    pub yaw: f32,
}

/// A handle of a blinker (`chblink`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlinkRef(pub i16);

/// A handle of the second expression (a movable block of the heap).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExpressionRef(pub i16);

/// The object of an expression handle (`func_8001B798`), opaque.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExpressionObject(pub u32);

/// T26. The character's block 2 (0x10C bytes).
#[derive(Clone, Debug, PartialEq)]
pub struct IntroCharacterState {
    /// +0: the three captions.
    pub captions: [[u8; CAPTION_SIZE]; 3],
    /// +0xC0: the character's event list.
    pub sequence: Option<AnimSequence>,
    /// +0xC2: the first blinker.
    pub blink_a: Option<BlinkRef>,
    /// +0xC4: the second blinker.
    pub blink_b: Option<BlinkRef>,
    /// +0xC6: the second expression.
    pub expression: Option<ExpressionRef>,
    /// +0xC8: the animation the cues were last registered for.
    pub last_animation: i32,
    /// +0xCC: the surface the last step probe found.
    pub step_surface: i32,
    /// +0xD0: the wheels' angles (the treads' rotation).
    pub wheel_angles: [f32; 2],
    /// +0xD8: the treads' texture scroll.
    pub tread_scroll: [f32; 2],
    /// +0xE0: the treads' texture offsets (the scroll as an integer).
    pub tread_offsets: [i16; 2],
    /// +0xE4: the current pose.
    pub pose: TreadPose,
    /// +0xF4: the previous pose.
    pub previous_pose: TreadPose,
    /// +0x104: the two tread props.
    pub treads: [Option<MarkerId>; 2],
}

impl Default for IntroCharacterState {
    fn default() -> Self {
        Self {
            captions: [[0; CAPTION_SIZE]; 3],
            sequence: None,
            blink_a: None,
            blink_b: None,
            expression: None,
            last_animation: 0,
            step_surface: 0,
            wheel_angles: [0.0; 2],
            tread_scroll: [0.0; 2],
            tread_offsets: [0; 2],
            pose: TreadPose::default(),
            previous_pose: TreadPose::default(),
            treads: [None; 2],
        }
    }
}

/// T27. A ROM vector the treads' scroll is measured along.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TreadAxis {
    /// `D_80805388_chintrochar`: the first tread's axis.
    First,
    /// `D_8080537C_chintrochar`: the second tread's axis.
    Second,
}

/// A bit of the actor's record the kind writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActorBit {
    /// Byte +0x94, bit 6 (`BitS148.b6`).
    Draw94Bit6,
    /// Byte +0x71, bit 5 (`BitS113.b5`).
    Kit71Bit5,
    /// Byte +0x70, bit 0 (`BitS112.b0`).
    Kit70Bit0,
    /// Byte +0x7B, bit 1 (`BitS123.b1`).
    Fade7BBit1,
    /// The lifecycle bit 19 (`unk64_19`): "visible when faded".
    Lifecycle19,
}

/// A point or rotation the draw hands to `func_800DE448`: the original passes the address of the actor's own field
/// or of a local.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DrawPoint<'a> {
    /// The actor's own position (first argument) or rotation (second argument).
    OfActor(ActorIndex),
    /// A value the draw computed.
    Local(&'a Vec3),
}

/// The ROM tables of the kind, one method per read.
pub trait CharacterTables: CueTables {
    /// Row `index` (0 to [`ROW_COUNT`] - 1) of the character table `D_80804790_chintrochar`.
    fn character_row(&mut self, index: usize) -> CharacterRow;
    /// The ROM vector of a tread.
    fn tread_axis(&mut self, axis: TreadAxis) -> Vec3;
    /// Bone `index` of the treads' props (`D_80805374_chintrochar`).
    fn tread_bone(&mut self, index: usize) -> i32;
    /// The mesh index of wheel `index` of the set (`D_80805308_chintrochar`, `D_80805310_chintrochar`).
    fn wheel_mesh(&mut self, set: usize, index: usize) -> i32;
    /// The two floats of the billboard's draw (`D_80805318_chintrochar`).
    fn billboard_pair(&mut self) -> [f32; 2];
}

/// The actor's record and its block 2.
pub trait CharacterActor: CuePoints {
    /// The actor's instance number (the record's bits 15 to 7).
    fn instance_number(&mut self, actor: ActorIndex) -> u32;
    /// The marker of an actor (`actor->unk0`).
    fn marker_of_actor(&mut self, actor: ActorIndex) -> MarkerId;
    /// Sets a bit of the record.
    fn set_actor_bit(&mut self, actor: ActorIndex, bit: ActorBit);
    /// Writes the lifecycle bit 16 (the character's visibility).
    fn set_lifecycle_16(&mut self, actor: ActorIndex, value: bool);
    /// The lifecycle bit 19.
    fn lifecycle_19(&mut self, actor: ActorIndex) -> bool;
    /// Sets the low nibble of the record's byte +0x77.
    fn set_kind_nibble(&mut self, actor: ActorIndex, value: u8);
    /// The record's rotation.
    fn rotation(&mut self, actor: ActorIndex) -> Vec3;
    /// Sets the record's rotation about x.
    fn set_rotation_x(&mut self, actor: ActorIndex, value: f32);
    /// The record's scale.
    fn scale(&mut self, actor: ActorIndex) -> f32;
    /// The record's draw flag bit 30 (`ICBits94.b30`).
    fn draw_bit_30(&mut self, actor: ActorIndex) -> bool;
    /// `func_80100094(actor, 2)`: the actor's block 2.
    fn character_state(&mut self, actor: ActorIndex) -> &mut IntroCharacterState;
    /// `func_80100074(actor, 2, 0x10C)`: gives the actor its block 2.
    fn allocate_character_state(&mut self, actor: ActorIndex);
}

/// What the kind asks of the rest of the game, one method per original callee (the concrete world forwards each
/// to the item its doc names).
pub trait CharacterServices: CharacterActor + CharacterTables + CutsceneState {
    /// `_subaddieDll_entrypoint_0`: the kit's init.
    fn init_kit(&mut self, actor: ActorIndex);
    /// `_subaddiefade_entrypoint_11`: sets the fade colour.
    fn set_fade_colour(&mut self, actor: ActorIndex, colour: [i32; 3]);
    /// `_subaddiefade_entrypoint_0`: the fade's value (0 when the character is faded out).
    fn fade_value(&mut self, actor: ActorIndex) -> i32;
    /// `func_8010A800`: sets the collision classes.
    fn set_target_class(&mut self, actor: ActorIndex, class: i32);
    /// `func_80108658`: sets the lighting options.
    fn set_lighting_options(&mut self, actor: ActorIndex, kit: u32, draw: u32);
    /// `func_8010A63C`: sets the prop flag.
    fn set_prop_flag(&mut self, actor: ActorIndex);
    /// `func_80103140`: sets the model and its animation.
    fn set_model(&mut self, actor: ActorIndex, model: u16, animation: u16);
    /// `func_800DA544`: sets a progress flag.
    fn set_progress_flag(&mut self, flag: i32);
    /// `func_800DA298`: a progress flag.
    fn progress_flag(&mut self, flag: i32) -> bool;
    /// `func_80105BE0`: sets the path's delete-at-end mode.
    fn set_delete_at_end(&mut self, actor: ActorIndex, mode: i32);
    /// `func_80108B04`: the last step of the first update.
    fn finish_first_update(&mut self, actor: ActorIndex, mode: i32);
    /// `func_8010588C`: follows the path.
    fn follow_path(&mut self, actor: ActorIndex);

    /// `_chanim_entrypoint_7`: gives the actor its block 0 (unit 2).
    fn init_anim_sequence(&mut self, actor: ActorIndex, cues: Option<CueCharacter>);
    /// `_chanim_entrypoint_6`: frees block 0 (unit 2).
    fn free_anim_sequence(&mut self, actor: ActorIndex);
    /// `_chanim_entrypoint_9`: updates block 0 (unit 2).
    fn update_anim_sequence(&mut self, actor: ActorIndex);
    /// `_chanim_entrypoint_8`: applies the slots (unit 2).
    fn apply_anim_slots(&mut self, actor: ActorIndex);
    /// `_chanim_entrypoint_1`: a slot's value (unit 2).
    fn set_anim_slot(&mut self, marker: MarkerId, slot: i32, value: i32);
    /// `_anseq_entrypoint_9` on the handle of the actor's event list: the lookup of the list's object (the original
    /// passes it to every push and to the run). The list itself is the port's value; the call is the lookup.
    fn sequence_object(&mut self, actor: ActorIndex);
    /// `_anseq_entrypoint_0`: empties an event list.
    fn clear_anim_sequence(&mut self, sequence: &mut AnimSequence) {
        sequence.clear();
    }
    /// `_anseq_entrypoint_6`: a new event list (unit 2).
    fn new_anim_sequence(&mut self) -> AnimSequence;
    /// `_anseq_entrypoint_5`: frees an event list (unit 2).
    fn free_anim_sequence_list(&mut self, sequence: AnimSequence);
    /// `func_80104248`: the actor's animation controller, a token.
    fn animation_controller(&mut self, actor: ActorIndex) -> u32;
    /// `_anseq_entrypoint_8`: runs the event list (unit 2).
    fn run_anim_sequence(
        &mut self,
        sequence: &mut AnimSequence,
        actor: ActorIndex,
        controller: u32,
    );
    /// `func_801022E4`: the id of the actor's animation.
    fn animation_id(&mut self, actor: ActorIndex) -> i32;

    /// `_suexpression_entrypoint_7`: sets up the first expression (block 1) of an actor.
    fn attach_expression(&mut self, actor: ActorIndex, block: i32, expression: i16);
    /// `_suexpression_entrypoint_12`: the first expression's look-at screen point.
    fn set_expression_focus(&mut self, actor: ActorIndex, x: f32, y: f32);
    /// `_suexpression_entrypoint_3`: the three counts of an expression set.
    fn expression_counts(&mut self, set: i32) -> [i32; 3];
    /// `func_8001B668`: a movable block for the second expression.
    fn new_expression_handle(&mut self, kind: i32, total: i32) -> ExpressionRef;
    /// `func_8001B798`: the object of a handle.
    fn expression_object(&mut self, handle: ExpressionRef) -> ExpressionObject;
    /// `_suexpression_entrypoint_6`: builds the second expression.
    fn build_expression(&mut self, object: ExpressionObject, set: i32, a: i32, b: i32, c: i32);
    /// `_suexpression_entrypoint_5`: starts the second expression.
    fn start_expression(&mut self, object: ExpressionObject, mode: i32);
    /// `_suexpression_entrypoint_10` on block 1: updates the first expression, looking at a point or at nothing.
    fn update_expression(&mut self, actor: ActorIndex, look_at: Option<Vec3>);
    /// `_suexpression_entrypoint_10` on the second expression.
    fn update_second_expression(&mut self, object: ExpressionObject, actor: ActorIndex);
    /// `_suexpression_entrypoint_19`: the second expression's message.
    fn second_expression_message(&mut self, object: ExpressionObject, actor: ActorIndex);
    /// `_suexpression_entrypoint_11`: the second expression's draw.
    fn draw_second_expression(&mut self, object: ExpressionObject, actor: ActorIndex);
    /// `func_8001B754`: frees the second expression's block.
    fn free_expression_handle(&mut self, handle: ExpressionRef);
    /// `func_8008FFE8`: the main player's camera.
    fn look_camera(&mut self) -> CameraRef;
    /// `func_8010FFB0`: the pose (position, rotation) of a camera.
    fn look_camera_pose(&mut self, camera: CameraRef) -> (Vec3, Vec3);
    /// `_chblink_entrypoint_1`: a new blinker of a kind.
    fn new_blink(&mut self, kind: i32) -> BlinkRef;
    /// `_chblink_entrypoint_2`: updates a blinker.
    fn update_blink(&mut self, blink: BlinkRef);
    /// `_chblink_entrypoint_3`: frees a blinker.
    fn free_blink(&mut self, blink: BlinkRef);
    /// `_chblink_entrypoint_4`: applies a blinker to the draw.
    fn draw_blink(&mut self, blink: BlinkRef);
    /// `_chbadshad_entrypoint_1`: the shadow at the actor's position.
    fn draw_shadow(&mut self, actor: ActorIndex, size: f32);

    /// `func_800DBFF8`: a new point buffer.
    fn new_point_buffer(&mut self) -> u32;
    /// Writes the marker's point buffer (`actor->unk0->unk4`).
    fn set_marker_points(&mut self, actor: ActorIndex, points: u32);
    /// `func_80105DFC`: attaches the follower.
    fn attach_follower(&mut self, actor: ActorIndex);
    /// `func_800AE020`: a new sound handle.
    fn new_sound_handle(&mut self) -> i32;
    /// Writes the marker's sound handle (`*(u16 *) &actor->unk0->unk10`).
    fn set_marker_sound_handle(&mut self, actor: ActorIndex, handle: u16);
    /// The marker's sound handle.
    fn marker_sound_handle(&mut self, actor: ActorIndex) -> u16;
    /// `func_800ADFE0`: frees a sound handle.
    fn free_sound_handle(&mut self, handle: u16);

    /// `_gldbstring_entrypoint_0`: opens a text bank.
    fn open_text_bank(&mut self, kind: i32, bank: i32) -> i32;
    /// `_gldbstring_entrypoint_1`: line `index` of a bank, up to its terminator.
    fn text_line(&mut self, bank: i32, index: i32) -> Vec<u8>;
    /// `_gldbstring_entrypoint_2`: closes a text bank.
    fn close_text_bank(&mut self, bank: i32);

    /// `func_800C6A7C`: the surface under a vertical ray from `top` to `bottom` (`None` without a hit): the
    /// material the contact holds, a token.
    fn probe_surface(&mut self, actor: ActorIndex, top: &Vec3, bottom: &Vec3) -> Option<u32>;
    /// `func_800C84B0`: the surface kind of a contact's material.
    fn surface_kind(&mut self, material: u32) -> i32;
    /// `_fxstep_entrypoint_15`: the footstep sound of a surface.
    fn step_sound(&mut self, surface: i32, variant: bool) -> Option<FootstepSound>;
    /// `func_800C4B64`: the pitch of the next positional play.
    fn set_step_pitch(&mut self, pitch: f32);
    /// `func_800C4B70`: the volume of the next positional play.
    fn set_step_volume(&mut self, volume: i32);
    /// `func_800C4B7C`: the sound of the next positional play.
    fn set_step_sound(&mut self, sound: i32);
    /// `func_8010D930`: plays the step at the actor's position with the ROM settings `D_808052F8_chintrochar`.
    fn play_step(&mut self, channel: i32, ids_bit: u32, actor: ActorIndex);
    /// Bit 0 of the word at +0x70 of the actor's record.
    fn ids_bit(&mut self, actor: ActorIndex) -> u32;

    /// `func_8010262C`: a section of the actor's model, a token (0 is none).
    fn model_section(&mut self, actor: ActorIndex, section: i32) -> i32;
    /// `func_800E0AFC`: an offset of a wheel's mesh.
    fn set_mesh_offset(&mut self, section: i32, index: i32, x: f32, y: f32, z: f32, w: f32);
    /// `func_800DF830`: the light mode.
    fn set_light_mode(&mut self, mode: i32);
    /// `func_80103D48`: the draw preparation's first step.
    fn prepare_draw_start(&mut self, actor: ActorIndex);
    /// `func_801015D0`: the draw preparation's middle step.
    fn prepare_draw_middle(&mut self, actor: ActorIndex);
    /// `func_80103D70`: the draw preparation's last step.
    fn prepare_draw_end(&mut self, actor: ActorIndex);

    /// `func_800B8C50`: starts the caption text's set-up.
    fn captions_reset(&mut self);
    /// `func_800B8C8C`: the captions' fade alpha.
    fn captions_alpha(&mut self, alpha: i32);
    /// `func_800B8C98`.
    fn captions_mode_a(&mut self, value: i32);
    /// `func_800B8CB0`.
    fn captions_mode_b(&mut self, value: i32);
    /// `func_800B7F14`: opens the captions' display list.
    fn captions_begin(&mut self, gfx: &mut DisplayList);
    /// `func_800B8F88`: a caption line (a buffer of block 2) at a height.
    fn caption_line(&mut self, gfx: &mut DisplayList, height: i32, actor: ActorIndex, index: usize);
    /// `func_800B811C`: closes the captions' display list.
    fn captions_end(&mut self, gfx: &mut DisplayList);

    /// `func_800DF4CC`: the billboard's rotation.
    fn set_billboard_rotation(&mut self, rotation: &Vec3);
    /// `func_800DF47C(func_801017D0, actor)`: the draw callback.
    fn set_draw_callback(&mut self, actor: ActorIndex);
    /// `func_8010347C`: the billboard's model data of the marker.
    fn billboard_data(&mut self, actor: ActorIndex) -> u32;
    /// `func_800DF944`: draws the billboard.
    fn draw_billboard(&mut self, gfx: &mut DisplayList, pair: [f32; 2], scale: f32, data: u32);
    /// `func_800E39A8`: the camera's position and rotation for the draw.
    fn draw_camera_pose(&mut self) -> (Vec3, Vec3);
    /// `func_801039E4`: the model data of the marker.
    fn model_data(&mut self, actor: ActorIndex) -> u32;
    /// `func_800DE448`: draws the model at a position with a rotation.
    fn draw_model_at(
        &mut self,
        position: DrawPoint<'_>,
        rotation: DrawPoint<'_>,
        scale: f32,
        data: u32,
    );
    /// `func_800DF440`: resets the draw's lights.
    fn reset_draw_lights(&mut self, value: i32);
    /// `func_80101970`: sets the actor's lights for the draw.
    fn set_actor_lights(&mut self, actor: ActorIndex);
    /// `func_800DF464`: the draw value.
    fn set_draw_value(&mut self, value: f32);

    /// `func_80108528`: spawns a tread prop at the owner's position.
    fn spawn_tread_prop(&mut self, owner: ActorIndex) -> ActorIndex;
    /// `func_80103110`: sets an actor's active state.
    fn set_active(&mut self, actor: ActorIndex, value: i32);
    /// `func_80102FDC`: scales an actor.
    fn set_scale(&mut self, actor: ActorIndex, scale: f32);
    /// `func_80103014`: updates a prop's position.
    fn update_prop_position(&mut self, actor: ActorIndex);
    /// `func_800DBEFC` into a prop's position: moves `prop` to the point of bone `bone` of `owner`'s model.
    fn move_prop_to_bone(&mut self, prop: ActorIndex, owner: ActorIndex, bone: i32);
    /// `func_800DBEFC` into the owner's current pose (block 2, +0xE4): the point of bone `bone`.
    fn pose_point(&mut self, owner: ActorIndex, bone: i32) -> Vec3;
    /// `func_801065A4`: the actor's model, a token (0 is none).
    fn actor_model(&mut self, actor: ActorIndex) -> i32;
    /// `_glid_entrypoint_0`: registers the vertex shift ([`shift_tread_vertices`]) of a group of a model.
    fn register_vertex_shift(&mut self, model: i32, group: i32, marker: MarkerId);
    /// `func_800D8FF8`: the frame's time step.
    fn frame_delta(&mut self) -> f32;
}

// ---- the table's row ----

/// The row of an actor (the helper of every function).
///
/// # Panics
///
/// "intro character row outside the table" for an instance number outside 50 to 136 (the original reads other
/// data; glitch candidate: the placements all lie inside).
pub fn character_row<W: CharacterActor + CharacterTables>(
    world: &mut W,
    actor: ActorIndex,
) -> CharacterRow {
    let instance = world.instance_number(actor);
    assert!(
        (FIRST_INSTANCE..=LAST_INSTANCE).contains(&instance),
        "intro character row outside the table"
    );
    world.character_row((instance - FIRST_INSTANCE) as usize)
}

// ---- the set-up ----

/// Sets up the character's first expression, and with the option the camera look-at and a second expression
/// (`func_80800000_chintrochar`).
#[doc(alias = "func_80800000_chintrochar")]
pub fn set_up_expression<W: CharacterServices>(world: &mut W, actor: ActorIndex) {
    let row = character_row(world, actor);
    world.attach_expression(actor, 1, row.expression);
    if row.options.has(CharacterOptions::LOOK_AT_CAMERA) {
        world.set_expression_focus(actor, 160.0, 120.0);
    }
    if row.options.has(CharacterOptions::SECOND_EXPRESSION) {
        let [first, second, third] = world.expression_counts(SECOND_EXPRESSION_SET);
        let total = first.wrapping_add(second).wrapping_add(third);
        let handle = world.new_expression_handle(0, total);
        world.character_state(actor).expression = Some(handle);
        let object = world.expression_object(handle);
        world.build_expression(object, SECOND_EXPRESSION_SET, third, first, second);
        world.start_expression(object, 2);
    }
}

/// The expression set of the second expression.
const SECOND_EXPRESSION_SET: i32 = 0x7B;

/// Applies the row's kit and draw flags to the actor (`func_808000FC_chintrochar`; the original is called
/// without the actor, which passes through, Q-4dL2-9). The two top bits of both words are masked off before every
/// test.
#[doc(alias = "func_808000FC_chintrochar")]
pub fn apply_row_flags<W: CharacterServices>(world: &mut W, actor: ActorIndex) {
    let row = character_row(world, actor);
    let kit = row.kit & FLAG_MASK;
    let draw = row.draw & FLAG_MASK;
    if kit & 0x400 != 0 {
        world.init_kit(actor);
    }
    if draw & 0x8080_0000 != 0 {
        world.set_actor_bit(actor, ActorBit::Draw94Bit6);
    }
    if kit & 0x80_0000 != 0 {
        world.set_actor_bit(actor, ActorBit::Kit71Bit5);
    }
    if kit & 8 != 0 {
        world.set_actor_bit(actor, ActorBit::Kit70Bit0);
    }
    if draw & 0x8000_0010 != 0 {
        world.set_actor_bit(actor, ActorBit::Fade7BBit1);
        world.set_fade_colour(actor, row.fade.map(i32::from));
    }
    if kit & 0x2_0000 != 0 {
        world.set_target_class(actor, 2);
    }
    if kit & 0x40_0000 != 0 {
        world.set_target_class(actor, 3);
    }
    if kit & 0x100 != 0 {
        world.set_kind_nibble(actor, 1);
    }
    world.set_lighting_options(actor, kit, draw);
    if kit & 0x2_0000 != 0 {
        world.set_target_class(actor, 2);
    } else if kit & 0x40_0000 != 0 {
        world.set_target_class(actor, 3);
    } else {
        world.set_target_class(actor, 0);
    }
    if kit & 0x800 != 0 {
        world.set_prop_flag(actor);
    }
}

/// Gives the marker its point buffer, its follower and its sound handle, as the kit asks
/// (`func_808002FC_chintrochar`, message 0x29).
#[doc(alias = "func_808002FC_chintrochar")]
pub fn attach_model_points<W: CharacterServices>(world: &mut W, actor: ActorIndex) {
    let kit = character_row(world, actor).kit & FLAG_MASK;
    if kit & 0x40 != 0 {
        let points = world.new_point_buffer();
        world.set_marker_points(actor, points);
    }
    if kit & 0x1000 != 0 {
        world.attach_follower(actor);
    }
    if kit & 0x20 != 0 {
        let handle = world.new_sound_handle();
        world.set_marker_sound_handle(actor, handle as u16);
    }
}

/// Copies a text line into a caption's buffer (the original's `strcpy`).
///
/// # Panics
///
/// "intro character caption longer than its buffer" for a line that does not fit with its terminator (the
/// original overruns into the next buffer; glitch candidate: the text bank's lines are short).
fn copy_caption(buffer: &mut [u8; CAPTION_SIZE], text: &[u8]) {
    assert!(
        text.len() < CAPTION_SIZE,
        "intro character caption longer than its buffer"
    );
    buffer[..text.len()].copy_from_slice(text);
    buffer[text.len()] = 0;
}

/// Loads the captions of the instances 62 (two lines) and 53 (three lines) from the text bank
/// (`func_80800398_chintrochar`).
#[doc(alias = "func_80800398_chintrochar")]
pub fn load_captions<W: CharacterServices>(world: &mut W, actor: ActorIndex) {
    let bank = world.open_text_bank(0, CAPTION_BANK);
    let instance = world.instance_number(actor);
    let lines: &[i32] = match instance {
        TWO_LINE_INSTANCE => &[0, 1],
        THREE_LINE_INSTANCE => &[2, 4, 5],
        _ => &[],
    };
    for (caption, line) in lines.iter().enumerate() {
        let text = world.text_line(bank, *line);
        copy_caption(&mut world.character_state(actor).captions[caption], &text);
    }
    world.close_text_bank(CAPTION_BANK);
}

/// Applies the row: the flags, the model, and the options' set-ups (`func_80800484_chintrochar`).
#[doc(alias = "func_80800484_chintrochar")]
pub fn set_up_character<W: CharacterServices>(world: &mut W, actor: ActorIndex) {
    let row = character_row(world, actor);
    apply_row_flags(world, actor);
    world.set_model(actor, row.model, row.animation);
    if row.options.has(CharacterOptions::EXPRESSION) {
        set_up_expression(world, actor);
    }
    if row.options.has(CharacterOptions::CAPTIONS) {
        load_captions(world, actor);
    }
    if row.options.has(CharacterOptions::WHEELS) {
        init_treads(world, actor);
    }
    if row.options.has(CharacterOptions::PROGRESS_SLOT) {
        world.set_progress_flag(PROGRESS_FLAG);
    }
}

/// The progress flag the character's slot 0xD follows.
const PROGRESS_FLAG: i32 = 0xD;

/// The first update: the block 0 and 2, the event list, the set-up and the blinkers
/// (`func_80800540_chintrochar`).
#[doc(alias = "func_80800540_chintrochar")]
pub fn character_first_update<W: CharacterServices>(world: &mut W, actor: ActorIndex) {
    world.set_actor_bit(actor, ActorBit::Lifecycle19);
    let row = character_row(world, actor);
    let cues = (row.cue_character != 0).then(|| CueCharacter(i32::from(row.cue_character)));
    world.init_anim_sequence(actor, cues);
    world.allocate_character_state(actor);
    let sequence = world.new_anim_sequence();
    {
        let state = world.character_state(actor);
        state.sequence = Some(sequence);
        state.last_animation = 0;
    }
    set_up_character(world, actor);
    world.set_delete_at_end(actor, 1);
    let blink_a = if row.options.has(CharacterOptions::BLINK) {
        Some(world.new_blink(0))
    } else {
        None
    };
    world.character_state(actor).blink_a = blink_a;
    let blink_b = if row.options.has(CharacterOptions::BLINK_B_1) {
        Some(world.new_blink(1))
    } else if row.options.has(CharacterOptions::BLINK_B_2) {
        Some(world.new_blink(2))
    } else {
        None
    };
    world.character_state(actor).blink_b = blink_b;
    world.finish_first_update(actor, 0);
}

/// The removal: frees the sound handle, the animation block, the event list, the blinkers and the second
/// expression (`func_80800648_chintrochar`).
#[doc(alias = "func_80800648_chintrochar")]
pub fn character_on_remove<W: CharacterServices>(world: &mut W, actor: ActorIndex) {
    let kit = character_row(world, actor).kit & FLAG_MASK;
    if kit & 0x20 != 0 {
        let handle = world.marker_sound_handle(actor);
        if handle != 0 {
            world.free_sound_handle(handle);
            world.set_marker_sound_handle(actor, 0);
        }
    }
    world.free_anim_sequence(actor);
    let state = world.character_state(actor);
    let (sequence, blink_a, blink_b, expression) = (
        state.sequence.take(),
        state.blink_a.take(),
        state.blink_b.take(),
        state.expression.take(),
    );
    if let Some(sequence) = sequence {
        world.free_anim_sequence_list(sequence);
    }
    if let Some(blink) = blink_a {
        world.free_blink(blink);
    }
    if let Some(blink) = blink_b {
        world.free_blink(blink);
    }
    if let Some(handle) = expression {
        world.free_expression_handle(handle);
    }
}

// ---- the cues ----

/// Registers the animation's cues on the character's event list (`func_8080071C_chintrochar`): the list is
/// cleared and the animation's script, if it has one, runs.
///
/// # Panics
///
/// "intro character without an event list" when the first update has not given it one (glitch candidate: the
/// original reads a list through the handle 0).
#[doc(alias = "func_8080071C_chintrochar")]
pub fn register_character_cues<W: CharacterServices>(
    world: &mut W,
    actor: ActorIndex,
    animation: i32,
) {
    let marker = world.marker_of_actor(actor);
    world.sequence_object(actor);
    let mut sequence = world
        .character_state(actor)
        .sequence
        .take()
        .expect("intro character without an event list");
    world.clear_anim_sequence(&mut sequence);
    if let Some(script) = character_cue_script(animation) {
        run_cue_script(world, script, marker, &mut sequence);
    }
    world.character_state(actor).sequence = Some(sequence);
}

pub use cue_script::character_cue_script;

mod cue_script;

// ---- the footsteps ----

/// Probes the surface under the character: a ray from 100 above to 100 below its position; a hit stores the
/// surface's kind in block 2 (`func_80803388_chintrochar`).
#[doc(alias = "func_80803388_chintrochar")]
pub fn probe_step_surface<W: CharacterServices>(world: &mut W, actor: ActorIndex) {
    let position = world.actor_position(actor);
    let mut bottom = Vec3::default();
    let mut top = Vec3::default();
    vec3::copy(&mut bottom, &position);
    vec3::copy(&mut top, &position);
    bottom.y -= 100.0;
    top.y += 100.0;
    if let Some(material) = world.probe_surface(actor, &top, &bottom) {
        let kind = world.surface_kind(material);
        world.character_state(actor).step_surface = kind;
    }
}

/// Plays a footstep (`func_80803418_chintrochar`, message 0x5A with 0 or 1): the sound of the probed surface
/// at the character's position.
#[doc(alias = "func_80803418_chintrochar")]
pub fn play_footstep<W: CharacterServices>(world: &mut W, actor: ActorIndex, mode: i32) {
    probe_step_surface(world, actor);
    let surface = world.character_state(actor).step_surface;
    if let Some(sound) = world.step_sound(surface, mode != 0) {
        world.set_step_pitch(sound.pitch);
        world.set_step_volume(sound.volume);
        world.set_step_sound(sound.sound);
        let ids_bit = world.ids_bit(actor);
        world.play_step(2, ids_bit, actor);
    }
}

// ---- the update ----

/// The character's update (`func_808034C4_chintrochar`): follows the path, runs the treads, registers the cues
/// when the animation changed, runs its event list, the blinkers and the expressions, keeps the fade's
/// visibility bit and draws the shadow.
///
/// # Panics
///
/// "intro character tread before its spawn" for a tread prop that message 0x3D has not spawned (glitch
/// candidate, traced: the first update's message spawns them before the update); the panics of
/// [`register_character_cues`].
#[doc(alias = "func_808034C4_chintrochar")]
pub fn character_update<W: CharacterServices>(world: &mut W, actor: ActorIndex) {
    let row = character_row(world, actor);
    let options = row.options;
    world.sequence_object(actor);
    world.follow_path(actor);
    if options.has(CharacterOptions::FLAT) {
        world.set_rotation_x(actor, 0.0);
    }
    if options.has(CharacterOptions::WHEELS) {
        update_treads(world, actor);
    }
    if options.has(CharacterOptions::TREAD_PROPS) {
        for index in 0..2 {
            let tread = world.character_state(actor).treads[index]
                .expect("intro character tread before its spawn");
            let tread_actor = world.marker_actor(tread);
            place_tread(world, actor, tread_actor, index);
        }
    }
    let animation = world.animation_id(actor);
    if animation != world.character_state(actor).last_animation {
        world.character_state(actor).last_animation = animation;
        register_character_cues(world, actor, animation);
    }
    let controller = world.animation_controller(actor);
    let mut sequence = world
        .character_state(actor)
        .sequence
        .take()
        .expect("intro character without an event list");
    world.run_anim_sequence(&mut sequence, actor, controller);
    world.character_state(actor).sequence = Some(sequence);
    let (blink_a, blink_b) = {
        let state = world.character_state(actor);
        (state.blink_a, state.blink_b)
    };
    if let Some(blink) = blink_a {
        world.update_blink(blink);
    }
    if let Some(blink) = blink_b {
        world.update_blink(blink);
    }
    world.update_anim_sequence(actor);
    if options.has(CharacterOptions::PROGRESS_SLOT) {
        let marker = world.marker_of_actor(actor);
        let flag = world.progress_flag(PROGRESS_FLAG);
        world.set_anim_slot(marker, PROGRESS_FLAG, i32::from(flag));
    }
    if options.has(CharacterOptions::EXPRESSION) {
        update_face(world, actor, options);
    }
    if let Some(handle) = world.character_state(actor).expression {
        let object = world.expression_object(handle);
        world.update_second_expression(object, actor);
    }
    let visible = world.fade_value(actor) != 0 && world.lifecycle_19(actor);
    world.set_lifecycle_16(actor, visible);
    if row.shadow_size > 0.0 {
        world.draw_shadow(actor, row.shadow_size);
    }
}

/// The first expression's update, looking at the main player's camera with the option
/// (`func_808034C4_chintrochar`'s face part).
fn update_face<W: CharacterServices>(world: &mut W, actor: ActorIndex, options: CharacterOptions) {
    if options.has(CharacterOptions::LOOK_AT_CAMERA) {
        let camera = world.look_camera();
        let (position, _rotation) = world.look_camera_pose(camera);
        world.update_expression(actor, Some(position));
    } else {
        world.update_expression(actor, None);
    }
}

/// The wheels' message (`func_8080374C_chintrochar`, message 0x9C): the second expression's message, and with the
/// option the mesh offsets of the three wheels of each side.
#[doc(alias = "func_8080374C_chintrochar")]
pub fn turn_wheels<W: CharacterServices>(world: &mut W, actor: ActorIndex) {
    if let Some(handle) = world.character_state(actor).expression {
        let object = world.expression_object(handle);
        world.second_expression_message(object, actor);
    }
    let options = character_row(world, actor).options;
    if options.has(CharacterOptions::WHEELS) {
        let section = world.model_section(actor, WHEEL_SECTION);
        if section != 0 {
            let angles = world.character_state(actor).wheel_angles;
            for (set, angle) in angles.into_iter().enumerate() {
                for index in 0..3 {
                    let mesh = world.wheel_mesh(set, index);
                    world.set_mesh_offset(section, mesh, -1.0, angle, 0.0, 0.0);
                }
            }
        }
    }
}

/// The section of the model that holds the wheels.
const WHEEL_SECTION: i32 = 6;

/// The draw's preparation (`func_80803888_chintrochar`, message 0x1F): the draw's set-up, the slots, the
/// blinkers, the second expression and the light mode.
#[doc(alias = "func_80803888_chintrochar")]
pub fn prepare_character_draw<W: CharacterServices>(world: &mut W, actor: ActorIndex) {
    let options = character_row(world, actor).options;
    world.prepare_draw_start(actor);
    world.apply_anim_slots(actor);
    let (blink_a, blink_b, expression) = {
        let state = world.character_state(actor);
        (state.blink_a, state.blink_b, state.expression)
    };
    if let Some(blink) = blink_a {
        world.draw_blink(blink);
    }
    if let Some(blink) = blink_b {
        world.draw_blink(blink);
    }
    world.prepare_draw_middle(actor);
    if let Some(handle) = expression {
        let object = world.expression_object(handle);
        world.draw_second_expression(object, actor);
    }
    if options.has(CharacterOptions::LIGHT_MODE_2) {
        world.set_light_mode(2);
    } else if options.has(CharacterOptions::LIGHT_MODE_0) {
        world.set_light_mode(0);
    } else if options.has(CharacterOptions::LIGHT_MODE_3) {
        world.set_light_mode(3);
    }
    world.prepare_draw_end(actor);
}

/// The heights of the caption lines (`func_800B8F88`'s second argument).
const CAPTION_HEIGHTS: [i32; 3] = [0xB6, 0xC2, 0xCE];

/// Draws the captions on top of the character (`func_80803990_chintrochar`): two lines for the instance 62,
/// three for 53.
#[doc(alias = "func_80803990_chintrochar")]
pub fn draw_captions<W: CharacterServices>(
    world: &mut W,
    actor: ActorIndex,
    gfx: &mut DisplayList,
) {
    world.captions_reset();
    let alpha = world.fade_value(actor);
    world.captions_alpha(alpha);
    world.captions_mode_a(0);
    world.captions_mode_b(1);
    world.captions_begin(gfx);
    let lines = match world.instance_number(actor) {
        TWO_LINE_INSTANCE => 2,
        THREE_LINE_INSTANCE => 3,
        _ => 0,
    };
    for (index, height) in CAPTION_HEIGHTS.iter().take(lines).enumerate() {
        world.caption_line(gfx, *height, actor, index);
    }
    world.captions_end(gfx);
}

/// The character's draw (`func_80803A78_chintrochar`): the billboard sprite or the model (the special draw), or
/// the plain model, with the captions on top.
#[doc(alias = "func_80803A78_chintrochar")]
pub fn draw_character<W: CharacterServices>(
    world: &mut W,
    actor: ActorIndex,
    gfx: &mut DisplayList,
) {
    let row = character_row(world, actor);
    let options = row.options;
    let scale = world.scale(actor);
    if options.has(CharacterOptions::SPECIAL_DRAW) {
        if options.has(CharacterOptions::BILLBOARD) {
            let mut pair = world.billboard_pair();
            let sub = world.instance_number(actor).wrapping_sub(FIRST_INSTANCE);
            if sub == 3 || sub == 4 {
                pair[1] -= 20.0;
            }
            let yaw = world.rotation(actor).y;
            if !options.has(CharacterOptions::NO_YAW) && yaw != 0.0 {
                let mut rotation = Vec3::default();
                vec3::set(&mut rotation, 0.0, yaw, 0.0);
                world.set_billboard_rotation(&rotation);
            }
            world.set_draw_callback(actor);
            let data = world.billboard_data(actor);
            world.draw_billboard(gfx, pair, scale * 0.35, data);
        } else {
            let (camera_position, camera_rotation) = world.draw_camera_pose();
            let mut ahead = Vec3::default();
            vec3::rotate_xyz(&mut ahead, &camera_rotation, 0.0, 0.0, -1000.0);
            vec3::add_assign(&mut ahead, &camera_position);
            world.set_draw_callback(actor);
            let rotation = if options.has(CharacterOptions::NO_YAW) {
                DrawPoint::Local(&camera_rotation)
            } else {
                DrawPoint::OfActor(actor)
            };
            let data = world.model_data(actor);
            world.draw_model_at(DrawPoint::Local(&ahead), rotation, scale, data);
        }
    } else {
        if world.draw_bit_30(actor) {
            world.reset_draw_lights(0);
        } else {
            world.set_actor_lights(actor);
        }
        if options.has(CharacterOptions::DRAW_VALUE) {
            world.set_draw_value(row.draw_value);
        }
        world.set_draw_callback(actor);
        let data = world.model_data(actor);
        world.draw_model_at(
            DrawPoint::OfActor(actor),
            DrawPoint::OfActor(actor),
            scale,
            data,
        );
    }
    if options.has(CharacterOptions::CAPTIONS) {
        draw_captions(world, actor, gfx);
    }
}

/// The message hook of the kind (`func_80803D0C_chintrochar`): 0x29 the model points, 0x9C the wheels, 0x1F the
/// draw's preparation, 0x5A with 0 or 1 a footstep, 0x3D the spawn of the two tread props. Returns whether the
/// message was handled.
#[doc(alias = "func_80803D0C_chintrochar")]
pub fn character_on_message<W: CharacterServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> bool {
    match message {
        Message::RESOURCES_ACQUIRED => attach_model_points(world, actor),
        Message::POSE => turn_wheels(world, actor),
        Message::PRE_DRAW => prepare_character_draw(world, actor),
        Message::CUE_STEP => {
            if argument == 0 || argument == 1 {
                play_footstep(world, actor, argument);
            }
        }
        Message::AFTER_LOOP => {
            if character_row(world, actor)
                .options
                .has(CharacterOptions::TREAD_PROPS)
            {
                for index in 0..2 {
                    let prop = world.spawn_tread_prop(actor);
                    let marker = world.marker_of_actor(prop);
                    world.character_state(actor).treads[index] = Some(marker);
                    world.set_active(prop, 1);
                    world.set_scale(prop, 1.5);
                }
            }
        }
        _ => return false,
    }
    true
}

/// The kind's hooks (`chintrochar_entrypoint_0`): the update, the draw, the removal, the first update and the
/// message hook; the rest of the descriptor is initialised data of the build.
#[doc(alias = "chintrochar_entrypoint_0")]
#[doc(alias = "_chintrochar_entrypoint_0")]
pub fn intro_character_entry<W: CharacterServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(character_update::<W>),
        draw: Some(intro_character_draw::<W>),
        on_remove: Some(character_on_remove::<W>),
        first_update: Some(character_first_update::<W>),
        on_message: Some(intro_character_message::<W>),
        ..ActorInfo::default()
    }
}

/// The draw hook of the descriptor.
fn intro_character_draw<W: CharacterServices>(
    world: &mut W,
    actor: ActorIndex,
    gfx: &mut DisplayList,
) {
    draw_character(world, actor, gfx);
}

/// The message hook of the descriptor: the reply is 1 when the message was handled.
fn intro_character_message<W: CharacterServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    i32::from(character_on_message(world, actor, message, argument))
}

// ---- the treads ----

/// Sets the wheels' angles to zero and both poses to the character's position and yaw
/// (`func_80803E98_chintrochar`).
#[doc(alias = "func_80803E98_chintrochar")]
pub fn init_treads<W: CharacterServices>(world: &mut W, actor: ActorIndex) {
    let position = world.actor_position(actor);
    let yaw = world.rotation(actor).y;
    let state = world.character_state(actor);
    state.wheel_angles = [0.0; 2];
    vec3::copy(&mut state.previous_pose.position, &position);
    vec3::copy(&mut state.pose.position, &position);
    state.previous_pose.yaw = yaw;
    state.pose.yaw = yaw;
}

/// Places a tread prop at its bone and updates its position (`func_80803F24_chintrochar`): with valid points the
/// prop's position is the bone's point.
#[doc(alias = "func_80803F24_chintrochar")]
pub fn place_tread<W: CharacterServices>(
    world: &mut W,
    actor: ActorIndex,
    tread: ActorIndex,
    index: usize,
) {
    if world.points_valid(actor) {
        let bone = world.tread_bone(index);
        world.move_prop_to_bone(tread, actor, bone);
    }
    world.update_prop_position(tread);
}

/// Updates the treads (`func_80803F7C_chintrochar`): with valid points the pose is the bone points 7 and 8 and
/// the yaw between them and the previous point; both treads scroll; the vertex shift is registered; the previous
/// pose is the current one.
#[doc(alias = "func_80803F7C_chintrochar")]
pub fn update_treads<W: CharacterServices>(world: &mut W, actor: ActorIndex) {
    if world.points_valid(actor) {
        let front = world.pose_point(actor, 7);
        let marker = world.marker_of_actor(actor);
        let back = world.bone_point(marker, 8);
        let state = world.character_state(actor);
        state.pose.position = front;
        state.pose.yaw = angle::yaw_between_points(&back, &state.previous_pose.position);
    }
    scroll_tread(world, actor, 0, -1.0, TreadAxis::First);
    scroll_tread(world, actor, 1, 1.0, TreadAxis::Second);
    register_tread_shift(world, actor);
    let state = world.character_state(actor);
    state.previous_pose = state.pose;
}

/// Scrolls one tread by the distance its axis point moved (`func_80804054_chintrochar`): the scroll is stored,
/// then converted to an integer twice (the wrap test, then the offset), as the original does.
#[doc(alias = "func_80804054_chintrochar")]
pub fn scroll_tread<W: CharacterServices>(
    world: &mut W,
    actor: ActorIndex,
    index: usize,
    direction: f32,
    axis: TreadAxis,
) {
    let delta = world.frame_delta();
    let axis = world.tread_axis(axis);
    let position = world.actor_position(actor);
    let state = world.character_state(actor);
    let mut current = Vec3::default();
    vec3::rotate_y(&mut current, &axis, state.pose.yaw);
    vec3::add_assign(&mut current, &state.pose.position);
    let mut previous = Vec3::default();
    vec3::rotate_y(&mut previous, &axis, state.previous_pose.yaw);
    vec3::add_assign(&mut previous, &state.previous_pose.position);
    let distance = vec3::distance(&current, &previous);
    let sign = if vec3::equal(&position, &state.previous_pose.position) {
        let side = angle::signed_angle_difference(state.previous_pose.yaw, state.pose.yaw);
        (if side <= 0.0 { 1.0 } else { -1.0 }) * direction
    } else {
        1.0
    };
    state.tread_scroll[index] += distance * 12.0 * sign * 64.0 * delta;
    let whole = truncate_to_i32(state.tread_scroll[index]);
    if whole >= SCROLL_WRAP {
        state.tread_scroll[index] -= SCROLL_WRAP as f32;
    } else if whole < 0 {
        state.tread_scroll[index] += SCROLL_WRAP as f32;
    }
    state.tread_offsets[index] = truncate_to_i32(state.tread_scroll[index]) as i16;
    state.wheel_angles[index] += distance * 0.013_333_334 * sign * 57.295_78;
}

/// Registers the vertex shift of the model's two vertex groups (`func_80804238_chintrochar`).
#[doc(alias = "func_80804238_chintrochar")]
pub fn register_tread_shift<W: CharacterServices>(world: &mut W, actor: ActorIndex) {
    let model = world.actor_model(actor);
    if model != 0 {
        let marker = world.marker_of_actor(actor);
        world.register_vertex_shift(model, 1, marker);
        world.register_vertex_shift(model, 2, marker);
    }
}

/// A record of the vertex groups the shift reads and writes (0x10 bytes; only the texture coordinate is written).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VertexShiftRecord {
    /// +0: the position.
    pub position: [i16; 3],
    /// +6: the flag.
    pub flag: u16,
    /// +8: the texture's s coordinate.
    pub texture_s: i16,
    /// +0xA: the texture's t coordinate.
    pub texture_t: i16,
    /// +0xC: the colour or normal bytes.
    pub colour: [u8; 4],
}

/// The vertex shift of a tread's group (`chintrochar_entrypoint_1`, the callback of the model's vertex groups):
/// every destination vertex's texture coordinate is the source's plus the tread's offset; groups 1 and 2 are the
/// two treads, any other group does nothing.
#[doc(alias = "chintrochar_entrypoint_1")]
#[doc(alias = "_chintrochar_entrypoint_1")]
pub fn shift_tread_vertices<W: CharacterServices>(
    world: &mut W,
    group: i32,
    source: &[VertexShiftRecord],
    destination: &mut [VertexShiftRecord],
    count: i32,
    marker: MarkerId,
) {
    let actor = world.marker_actor(marker);
    let tread = match group {
        1 => 0,
        2 => 1,
        _ => return,
    };
    let offset = world.character_state(actor).tread_offsets[tread];
    for index in 0..usize::try_from(count).unwrap_or(0) {
        destination[index].texture_t = source[index].texture_t.wrapping_add(offset);
    }
}

#[cfg(test)]
mod tests;
