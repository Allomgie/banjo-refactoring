//! The ice cubes of Hailfire Peaks (`overlays/ch/mrsicecube.c`, overlay `chmrsicecube`, 14
//! functions): a cube holds another actor, or the actor placed at a prop, talks to the player,
//! creaks, and when it is drilled or shot lets its captive go with a bounce. Variant 0 is Mildred
//! ([`MILDRED_FREED`] is set when she is let go).
//!
//! | Original | Rust |
//! |---|---|
//! | `chmrsicecube_entrypoint_0`, `_1` | [`mildred_info`], [`info`] |
//! | `func_80800018_chmrsicecube` | [`first_update`] |
//! | `func_808000BC_chmrsicecube` | [`update`] |
//! | `func_80800260_chmrsicecube` | [`on_message`] |
//! | `func_808003BC_chmrsicecube` | [`draw`] |
//! | `func_8080043C_chmrsicecube` | [`find_actor`] |
//! | `func_8080048C_chmrsicecube` | [`find_by_prop`] |
//! | `func_80800508_chmrsicecube` | [`capture`] |
//! | `func_80800634_chmrsicecube` | [`approach`] |
//! | `func_8080066C_chmrsicecube` | [`hold_point`] |
//! | `func_808006C4_chmrsicecube` | [`release`] |
//! | `func_80800818_chmrsicecube` | [`shatter`] |
//! | `func_80800898_chmrsicecube` | [`creak`] |
//!
//! - **\[D\] The services are one narrow trait.** [`IceCubeServices`] adds, to the breakables'
//!   [`BreakServices`], the callees whose port items are bound by more than the framework. The
//!   kit's direct items (the prop flag, the collidable bit, the searches by id and placement,
//!   the link, the kind's flags) are called directly.
//! - **\[D\] The search list is a slice.** The original writes the id into a one-entry list in
//!   its data before the prop search; the port passes `&[id]`.
//! - **\[D\] The captive's bits** (the blob shadow, the freeze, the marker's fixed bit) are the
//!   framework's views; the cube remembers only whether the captive had a blob shadow.
//! - **\[G\] A variant beyond the table of rows panics** (the original reads beside the table),
//!   as does a cube asked to draw or release with a marker-less shot.

use super::breakables::BreakServices;
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindBlock, KindEntry, KindState, local, local_mut};
use bt_core::math::vec3::{Vec3, distance_squared};
use bt_game_core::actors::framework::KindDataRef;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::deferred::word_marker;
use bt_game_core::actors::framework::draw::DrawHook;
use bt_game_core::actors::framework::draw::draw_with_kind;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, KindFlag, MessageHook, kind_has};
use bt_game_core::actors::framework::kit::find::{actor_by_placement, nearest_to_point};
use bt_game_core::actors::framework::kit::link::TrackedActor;
use bt_game_core::actors::framework::kit::talk::{ApproachRules, DialogRole, FormDialog};
use bt_game_core::actors::framework::markers::{
    MarkerId, clear_prop_flag, replace_prop_flag, set_collidable,
};
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::props::node::NodePropRef;
use bt_game_core::actors::framework::world::{ActorWorld, ParticleScriptRef, SoundScriptRef};
use bt_game_core::actors::framework::{block, block_mut};
use bt_game_core::subsystems::dialog::{DialogHooks, DialogId};
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::scene::DrawLayer;
use bt_render::gfx::display_list::DisplayList;

/// The overlay `chmrsicecube`'s place in the overlay table.
pub const OVERLAY: u16 = 307;
/// The descriptor of Mildred's cube (`D_8080099C_chmrsicecube`).
pub const MILDRED_CUBE_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_099C);
/// The descriptor of the other cubes (`D_808009E4_chmrsicecube`).
pub const CUBE_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_09E4);
/// The actor ids of the two kinds: the cube Mildred is in, and the others.
pub const MILDRED_CUBE: ActorId = ActorId(0x3E1);
pub const CUBE: ActorId = ActorId(0x3E2);

/// The id in a row that stands for an actor of that kind (any other is a prop's id).
pub const ACTOR_TARGET: u16 = 0x1F4;
/// The flag that says Mildred's cube can be touched, and the one set when she is freed.
pub const MILDRED_TOUCHABLE: GameFlag = GameFlag(0x1C5);
pub const MILDRED_FREED: GameFlag = GameFlag(0x378);

/// The variant's base: the placement value less this is the variant (0 is Mildred).
const VARIANT_BASE: i32 = 0x32;
/// Where a captive must be (squared) to be caught.
const CATCH_RANGE_SQUARED: f32 = 40000.0;
/// The cube's states: talking (waiting for the player), creaking before the break, the
/// stages of the release.
const WAITING: u32 = 2;
const THAWING: u32 = 3;
const THAWED: u32 = 4;
const TALKED: u32 = 5;
const DRILLED: u32 = 6;
const BREAKING: u32 = 7;
const BROKEN: u32 = 8;
/// The animation Mildred's cube plays at the ending cutscene.
const ENDING_ANIMATION: AnimationIndex = AnimationIndex(7);
/// The bone of the cube the captive follows, and the shake a drill gives.
const HOLD_BONE: i32 = 3;
const DRILL_SHAKE: i32 = 10;
/// Where the captive is held: this many units above the cube's position per unit of scale.
const HOLD_HEIGHT: f32 = 100.0;
/// The part of the model that shows whether the cube is closed.
const SHOWN_PART: i32 = 3;
/// The seconds into the animation at which the creak plays.
const CREAK_TIME: f32 = 0.1;
/// The dialog that Mildred's release starts, its options and argument.
const RELEASE_DIALOG: DialogId = DialogId(0x12D3);
const RELEASE_OPTIONS: u32 = 0x44;
const RELEASE_ARGUMENT: i16 = 0xA7;
/// The shatter's particles and its flash.
const SHATTER_COUNT: i32 = 12;
const FLASH_SCALE: f32 = 3.0;
/// The kind flags the release reads of the captive.
const SOLID_KIND: KindFlag = KindFlag(0x800);
const STAYS_ASLEEP_KIND: KindFlag = KindFlag(0x8000_0800);
const BIT_24_KIND: KindFlag = KindFlag(0x8000_0001);
/// Where the activation's search is within range: a variant other than 0 is deleted at once.
const ANY_VARIANT: i32 = 0;

/// What a row of the table holds: whom the cube catches and what its release bounces as.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CaptureRow {
    /// The id of the prop the captive is placed at, or [`ACTOR_TARGET`] for the nearest actor of
    /// the id of the row of the cube's own placement.
    pub target: u16,
    /// The row of the bounce table the released captive bounces as.
    pub bounce_row: u16,
}

/// The cube's local block: its variant (word 4).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IceCube {
    /// Word 4: the placement value less 0x32.
    pub variant: i32,
}

impl KindState for IceCube {}

/// Data block 0: the link to the captive and whether it had a blob shadow.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Trapped {
    /// The tracked captive.
    pub link: TrackedActor,
    /// +0x08: the captive's blob-shadow bit before it was caught.
    pub had_shadow: u32,
}

impl KindState for Trapped {}

/// Block 0, made with the actor.
fn trapped_block() -> KindBlock {
    let mut block = KindBlock::default();
    block.set(Trapped::default());
    block
}

/// The cubes' ROM content.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IceCubeData {
    /// `D_80800910_chmrsicecube`: the rows of the variants.
    pub rows: Vec<CaptureRow>,
    /// `D_80800A44_chmrsicecube`: the rules of the player's approach.
    pub rules: ApproachRules,
    /// `D_808008F0_chmrsicecube`: the texts of the approach, by transformation.
    pub texts: Vec<FormDialog>,
    /// `D_80800A2C_chmrsicecube`: the framing of the dialog camera.
    pub framing: [f32; 4],
    /// `D_80800A54_chmrsicecube`: the sound of Mildred's release.
    pub release_sound: SoundScriptRef,
    /// `D_80800A74_chmrsicecube`: the particles of the shatter.
    pub shatter_particles: ParticleScriptRef,
    /// `D_80800A64_chmrsicecube`: the sound of the shatter.
    pub shatter_sound: SoundScriptRef,
    /// `D_80800AB8_chmrsicecube`: the creak.
    pub creak_sound: SoundScriptRef,
}

/// What the cubes reach of the rest of the game besides the breakables' services: one method per
/// callee that leaves the content, with the original's name and the port item in its
/// documentation.
pub trait IceCubeServices: BreakServices {
    /// Starts the animation of a state and makes it the actor's state (`func_80102424`;
    /// `playback::play_animation`, `AnimationWorld + EngineWorld`).
    fn play_animation(&mut self, actor: ActorIndex, index: AnimationIndex);

    /// Whether the actor's animation has stopped (`func_80101DDC`; `playback::is_stopped`,
    /// `AnimationWorld`).
    fn is_stopped(&mut self, actor: ActorIndex) -> bool;

    /// Fetches the actor's data block `slot`; the typed block is then read with
    /// `block` (`func_80100094`).
    fn fetch_data_block(&mut self, actor: ActorIndex, slot: usize);

    /// False, after shaking the actor, if the main player drills it (`_subaddieDll_entrypoint_6`;
    /// `kit::util::shake_if_drilled`, `ActorWorld + PlayerWorld + PartyWorld + EngineWorld`).
    fn shake_if_drilled(&mut self, actor: ActorIndex, amount: i32) -> bool;

    /// Whether the player behind a marker drills the actor while standing on it
    /// (`_subaddieDll_entrypoint_5`; `kit::util::is_drilled_by`, `ActorWorld + PlayerWorld`).
    fn is_drilled_by(&mut self, actor: ActorIndex, other: MarkerId) -> bool;

    /// Sets the radius the actor is active in back to the kind's, or to everywhere
    /// (`_subaddieDll_entrypoint_4`; `kit::util::reset_activity_radius`, `ActorWorld`).
    fn reset_activity_radius(&mut self, actor: ActorIndex, everywhere: bool);

    /// The role of a dialog among a kind's texts for the main player (`_subaddiedialog_entrypoint_9`;
    /// `talk::role_of_dialog`, `ActorWorld + PlayerWorld + PartyWorld`).
    fn role_of_dialog(
        &mut self,
        actor: ActorIndex,
        dialog: i32,
        texts: &[FormDialog],
    ) -> DialogRole;

    /// The approach dialogs of a player by form (`_subaddiedialog_entrypoint_8`;
    /// `talk::approach_by_form`, `ApproachWorld`).
    fn approach_by_form(
        &mut self,
        actor: ActorIndex,
        point: &Vec3,
        rules: &ApproachRules,
        texts: &[FormDialog],
    ) -> Option<u32>;

    /// Starts a dialog and answers the word the dialog system answers
    /// (`_subaddiedialog_entrypoint_11` into `func_800C0534`; `DialogWorld::start_dialog`).
    fn start_dialog(
        &mut self,
        dialog: DialogId,
        options: u32,
        camera_target: Option<&Vec3>,
        owner: Option<MarkerId>,
        hooks: DialogHooks<Self>,
        argument: i16,
    ) -> u32
    where
        Self: Sized;

    /// Puts the scaled framing into the dialog camera's participant box
    /// (`_gcdialogcamera_entrypoint_3`; `dialog::camera::set_shot_scaled`, `DialogCameraBounds`).
    fn set_shot_scaled(&mut self, framing: &[f32; 4], scale: f32);

    /// Starts the bounce of a row for an actor (`_chbounce_entrypoint_5`;
    /// `physics::bounce::start_bounce`, `BounceEnv`).
    fn start_bounce(&mut self, row: usize, actor: ActorIndex) -> Option<ActorIndex>;

    /// Whether the current view sees a sphere (`func_800E3E8C`;
    /// `ViewWorld::current_view_sees_sphere`).
    fn current_view_sees_sphere(&mut self, centre: &Vec3, radius: f32) -> bool;

    /// The actor's model radius times its scale for drawing (`func_80103FB8`;
    /// `metrics::scaled_draw_radius`, `ActorWorld + ModelWorld`).
    fn scaled_draw_radius(&mut self, actor: ActorIndex) -> f32;

    /// The position of a bone of the actor's skeleton (`_subaddieskeleton_entrypoint_0`;
    /// `kit::skeleton::bone_position`, `ResourceWorld`).
    fn bone_position(&mut self, actor: ActorIndex, bone: i32) -> Option<Vec3>;

    /// The node prop of the ids that is nearest to a position, over the cubes around it
    /// (`_gccubesearch_entrypoint_6`; `prop_search::nearest_prop_with_ids_nearby`,
    /// `SpatialState + ActorWorld`).
    fn nearest_prop_with_ids_nearby(&mut self, ids: &[i32], position: &Vec3)
    -> Option<NodePropRef>;

    /// A node prop's position (`_gspropctrl_entrypoint_11`; `NodeProps::position`,
    /// `SpatialState`).
    fn prop_position(&mut self, prop: NodePropRef) -> Vec3;

    /// A node prop's placement number, the top 11 bits of its word +0x10 (`NodeLinks::placement`,
    /// `SpatialState`).
    fn prop_placement(&mut self, prop: NodePropRef) -> u32;

    /// Plays a sound once at a point of the actor, when the actor's animation has passed a time
    /// (`_subaddieaudioquick_entrypoint_3`; `kit::audio::play_one_shot_at`,
    /// `AnimationWorld + SoundWorld`).
    fn play_one_shot_at(
        &mut self,
        actor: ActorIndex,
        position: Option<&Vec3>,
        sound: SoundScriptRef,
        time: f32,
    ) -> bool;

    /// A flash of sparks at a point (`func_801094E0`; `effects::spawn_hit_flash`,
    /// `ParticleWorld + EffectTablesQuery`).
    fn spawn_hit_flash(&mut self, position: &Vec3, scale: f32);
}

/// The kinds of the unit with the actor id each is registered under: Mildred's cube and the
/// others.
pub fn ice_cube_kinds<W: IceCubeServices>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![
        (
            MILDRED_CUBE,
            KindEntry {
                data: MILDRED_CUBE_DATA,
                info: mildred_info::<W>,
            },
        ),
        (
            CUBE,
            KindEntry {
                data: CUBE_DATA,
                info: info::<W>,
            },
        ),
    ]
}

/// The descriptor of the cube Mildred is in.
#[doc(alias = "chmrsicecube_entrypoint_0")]
pub fn mildred_info<W: IceCubeServices>() -> ActorInfo<W> {
    info()
}

/// The descriptor of the other cubes: the hooks of this module.
#[doc(alias = "chmrsicecube_entrypoint_1")]
pub fn info<W: IceCubeServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W> as ActorHook<W>),
        draw: Some(draw::<W> as DrawHook<W>),
        first_update: Some(first_update::<W> as ActorHook<W>),
        on_message: Some(on_message::<W> as MessageHook<W>),
        data_blocks: [Some(trapped_block), None],
        ..ActorInfo::default()
    }
}

/// The cube's state number.
fn kind_state<W: ActorWorld>(world: &W, actor: ActorIndex) -> u32 {
    world.actors().get(actor).territory.kind_state()
}

/// The cube's variant.
fn variant_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> i32 {
    local::<W, IceCube>(world, actor).variant
}

/// The row of the cube's variant.
///
/// # Panics
///
/// If the variant is beyond the table.
fn row_of<W: IceCubeServices>(world: &W, actor: ActorIndex) -> CaptureRow {
    let variant = variant_of(world, actor);
    world.content().interactables.ice_cube.rows[variant as usize]
}

/// The captive's link, to change.
fn trapped_mut<W: ActorWorld>(world: &mut W, actor: ActorIndex) -> &mut Trapped {
    block_mut::<W, Trapped>(world, actor, 0)
}

/// The captive, if the link still holds it (a stale link is cleared).
fn captive<W: ActorWorld>(world: &mut W, actor: ActorIndex) -> Option<ActorIndex> {
    let mut link = block::<W, Trapped>(world, actor, 0).link;
    let found = link.actor(world.framework());
    trapped_mut(world, actor).link = link;
    found
}

/// Whether a target is too far from the cube for it to be caught.
fn too_far(distance_squared: f32) -> bool {
    distance_squared >= CATCH_RANGE_SQUARED
}

/// Sets the bit that says the cube is shown (the kind's second latch in the lifecycle word).
fn set_shown<W: ActorWorld>(world: &mut W, actor: ActorIndex, shown: bool) {
    world
        .actors_mut()
        .get_mut(actor)
        .lifecycle
        .set_kind_latch_2(shown);
}

/// The cube takes its variant from its placement; Mildred's cube is touchable by her flag, and
/// is gone once she is free (or waits in the ending cutscene).
#[doc(alias = "func_80800018_chmrsicecube")]
pub fn first_update<W: IceCubeServices>(world: &mut W, cube: ActorIndex) {
    world.fetch_data_block(cube, 0);
    world.set_draw_layer(cube, DrawLayer::DEFAULT);
    trapped_mut(world, cube).link.clear();
    let placement = world.actors().get(cube).behaviour.placement_value();
    let variant = placement as i32 - VARIANT_BASE;
    local_mut::<W, IceCube>(world, cube).variant = variant;
    if variant == 0 {
        let touchable = world.progress_flag(MILDRED_TOUCHABLE);
        set_collidable(world, cube, touchable);
        if world.ending_cutscene_runs() {
            world.play_animation(cube, ENDING_ANIMATION);
            return;
        }
        if world.progress_flag(MILDRED_FREED) {
            world.mark_for_deletion(cube);
        }
    }
}

/// The cube's states: it waits for the player's approach, creaks while it thaws or breaks, and
/// reacts to a drill; the captive follows it.
#[doc(alias = "func_808000BC_chmrsicecube")]
pub fn update<W: IceCubeServices>(world: &mut W, cube: ActorIndex) {
    world.fetch_data_block(cube, 0);
    let mut follow = false;
    match kind_state(world, cube) {
        WAITING => approach(world, cube),
        THAWING => {
            set_shown(world, cube, true);
            creak(world, cube);
            follow = true;
            if world.is_stopped(cube) {
                world.play_animation(cube, AnimationIndex(THAWED));
            }
        }
        TALKED => {
            follow = true;
            if world.is_stopped(cube) {
                set_shown(world, cube, false);
                world.play_animation(cube, AnimationIndex(WAITING));
            }
        }
        DRILLED => {
            if world.shake_if_drilled(cube, DRILL_SHAKE) {
                release(world, cube);
            }
        }
        BREAKING => {
            creak(world, cube);
            follow = true;
            set_shown(world, cube, true);
            if world.is_stopped(cube) {
                world.play_animation(cube, AnimationIndex(BROKEN));
            }
        }
        _ => {}
    }
    if let Some(captive) = captive(world, cube) {
        let hold = hold_point(world, cube);
        world.actors_mut().get_mut(captive).position = hold;
        if follow && let Some(bone) = world.bone_position(cube, HOLD_BONE) {
            let cube_y = world.actors().get(cube).position.y;
            world.actors_mut().get_mut(captive).position.y += bone.y - cube_y;
        }
    }
}

/// The cube's messages: a dialog's end opens the cube to a talk, a shot lets the captive go (or
/// starts the drill's thaw), the dialog camera is framed, and the activation catches the captive.
#[doc(alias = "func_80800260_chmrsicecube")]
pub fn on_message<W: IceCubeServices>(
    world: &mut W,
    cube: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::DIALOG_ENDED => {
            let dialog = i32::from((argument >> 16) as i16);
            let texts = world.content().interactables.ice_cube.texts.clone();
            if world.role_of_dialog(cube, dialog, &texts) == DialogRole::FIRST {
                set_collidable(world, cube, true);
            }
            world.play_animation(cube, AnimationIndex(TALKED));
        }
        Message::SHOT => {
            let other = word_marker(argument as u32).expect("the cube is shot by no marker");
            if world.is_drilled_by(cube, other) {
                world.actors_mut().get_mut(cube).set_active(true);
                world.reset_activity_radius(cube, true);
                world.play_animation(cube, AnimationIndex(DRILLED));
            } else {
                release(world, cube);
            }
        }
        Message::DIALOG_AIM_YOURSELF => {
            let framing = world.content().interactables.ice_cube.framing;
            let scale = world.actors().get(cube).scale;
            world.set_shot_scaled(&framing, scale);
        }
        Message::ACTIVATED => {
            world.fetch_data_block(cube, 0);
            match capture(world, cube) {
                Some(marker) => {
                    let mut link = block::<W, Trapped>(world, cube, 0).link;
                    link.track(world.framework(), Some(marker));
                    trapped_mut(world, cube).link = link;
                }
                None => {
                    if variant_of(world, cube) != ANY_VARIANT || !world.ending_cutscene_runs() {
                        world.mark_for_deletion(cube);
                    }
                }
            }
        }
        _ => return 0,
    }
    1
}

/// The cube draws its captive too when the view sees it, and shows its part of the model.
#[doc(alias = "func_808003BC_chmrsicecube")]
pub fn draw<W: IceCubeServices>(world: &mut W, cube: ActorIndex, list: &mut DisplayList) {
    let radius = world.scaled_draw_radius(cube);
    let position = world.actors().get(cube).position;
    if world.current_view_sees_sphere(&position, radius) {
        world.fetch_data_block(cube, 0);
        if let Some(captive) = captive(world, cube) {
            draw_with_kind(world, captive, list);
        }
        let shown = world.actors().get(cube).lifecycle.kind_latch_2();
        world.set_part_selector(SHOWN_PART, i32::from(shown));
        world.draw_standard(cube, list);
    }
}

/// The nearest actor of an id to the cube, and where it is.
#[doc(alias = "func_8080043C_chmrsicecube")]
pub fn find_actor<W: IceCubeServices>(
    world: &mut W,
    cube: ActorIndex,
    id: u16,
) -> Option<(ActorIndex, Vec3)> {
    let position = world.actors().get(cube).position;
    let nearest = nearest_to_point(world.framework(), &position, Some(ActorId(id)), None);
    nearest
        .actor
        .map(|found| (found, world.actors().get(found).position))
}

/// The actor placed at the nearest prop of an id, and where the prop is.
#[doc(alias = "func_8080048C_chmrsicecube")]
pub fn find_by_prop<W: IceCubeServices>(
    world: &mut W,
    cube: ActorIndex,
    id: u16,
) -> Option<(ActorIndex, Vec3)> {
    let position = world.actors().get(cube).position;
    let prop = world.nearest_prop_with_ids_nearby(&[i32::from(id)], &position)?;
    let placement = world.prop_placement(prop);
    let found = actor_by_placement(world.framework(), placement as i32)?;
    Some((found, world.prop_position(prop)))
}

/// Looks for the cube's captive by the row of its variant and, within range, catches it: it is
/// frozen, made untouchable and invisible and held at the cube; the marker of the captive.
#[doc(alias = "func_80800508_chmrsicecube")]
pub fn capture<W: IceCubeServices>(world: &mut W, cube: ActorIndex) -> Option<MarkerId> {
    let row = row_of(world, cube);
    world.fetch_data_block(cube, 0);
    let found = if row.target == ACTOR_TARGET {
        find_actor(world, cube, row.target)
    } else {
        find_by_prop(world, cube, row.target)
    };
    let (target, target_position) = found?;
    let cube_position = world.actors().get(cube).position;
    if too_far(distance_squared(&target_position, &cube_position)) {
        return None;
    }
    let had_shadow = world.actors().get(target).behaviour.has_blob_shadow();
    trapped_mut(world, cube).had_shadow = u32::from(had_shadow);
    set_collidable(world, target, false);
    clear_prop_flag(world, target);
    {
        let this = world.actors_mut().get_mut(target);
        this.freeze_animation(true);
        this.set_active(false);
        this.lifecycle.set_lifecycle_bit_24(false);
        this.lifecycle.set_visible(false);
        this.behaviour.set_has_blob_shadow(false);
    }
    let hold = hold_point(world, cube);
    world.actors_mut().get_mut(target).position = hold;
    if world.actors().get(target).behaviour.marker_fixed() {
        world.sync_marker_rotation(target);
    }
    world.actors().get(target).marker
}

/// The player's approach to the cube: the dialogs by form.
#[doc(alias = "func_80800634_chmrsicecube")]
pub fn approach<W: IceCubeServices>(world: &mut W, cube: ActorIndex) {
    let data = world.content().interactables.ice_cube.clone();
    let position = world.actors().get(cube).position;
    world.approach_by_form(cube, &position, &data.rules, &data.texts);
}

/// Where the captive is held: above the cube, by its scale.
#[doc(alias = "func_8080066C_chmrsicecube")]
pub fn hold_point<W: ActorWorld>(world: &W, cube: ActorIndex) -> Vec3 {
    let this = world.actors().get(cube);
    let mut point = this.position;
    point.y += this.scale * HOLD_HEIGHT;
    point
}

/// Lets the captive go (Mildred's release is a dialog, a sound and her flag): the captive gets
/// its bits back and bounces away, the cube shatters and is gone.
#[doc(alias = "func_808006C4_chmrsicecube")]
pub fn release<W: IceCubeServices>(world: &mut W, cube: ActorIndex) {
    world.fetch_data_block(cube, 0);
    let captive = captive(world, cube);
    let variant = variant_of(world, cube);
    if variant == 0 {
        let marker = world.actors().get(cube).marker;
        world.start_dialog(
            RELEASE_DIALOG,
            RELEASE_OPTIONS,
            None,
            marker,
            DialogHooks::default(),
            RELEASE_ARGUMENT,
        );
        let position = world.actors().get(cube).position;
        let sound = world.content().interactables.ice_cube.release_sound;
        world.play_one_shot(cube, &position, sound);
        world.set_progress_flag(MILDRED_FREED);
    }
    if let Some(captive) = captive {
        trapped_mut(world, cube).link.clear();
        set_collidable(world, captive, true);
        let solid = kind_has(world, captive, SOLID_KIND);
        replace_prop_flag(world, captive, solid);
        let asleep = kind_has(world, captive, STAYS_ASLEEP_KIND);
        let bit_24 = kind_has(world, captive, BIT_24_KIND);
        // The original stores the word into a one-bit field: its low bit.
        let had_shadow = block::<W, Trapped>(world, cube, 0).had_shadow & 1 != 0;
        {
            let this = world.actors_mut().get_mut(captive);
            this.freeze_animation(false);
            this.set_active(!asleep);
            this.lifecycle.set_lifecycle_bit_24(bit_24);
            this.lifecycle.set_visible(true);
            this.behaviour.set_has_blob_shadow(had_shadow);
        }
        let row = row_of(world, cube);
        world.start_bounce(usize::from(row.bounce_row), captive);
    }
    shatter(world, cube);
    world.mark_for_deletion(cube);
}

/// The shatter: particles, a sound and a flash at the cube's centre.
#[doc(alias = "func_80800818_chmrsicecube")]
pub fn shatter<W: IceCubeServices>(world: &mut W, cube: ActorIndex) {
    let centre = hold_point(world, cube);
    let (position, scale) = {
        let this = world.actors().get(cube);
        (this.position, this.scale)
    };
    let data = world.content().interactables.ice_cube.clone();
    world.create_from_script(
        &centre,
        Some(&position),
        scale,
        SHATTER_COUNT,
        data.shatter_particles,
    );
    world.play_one_shot(cube, &centre, data.shatter_sound);
    world.spawn_hit_flash(&centre, scale * FLASH_SCALE);
}

/// The cube creaks, once, early in its animation.
#[doc(alias = "func_80800898_chmrsicecube")]
pub fn creak<W: IceCubeServices>(world: &mut W, cube: ActorIndex) {
    let position = world.actors().get(cube).position;
    let sound = world.content().interactables.ice_cube.creak_sound;
    world.play_one_shot_at(cube, Some(&position), sound, CREAK_TIME);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A target is out of reach from exactly the range on (the oracle's random distances never land on it).
    #[test]
    fn a_target_is_out_of_reach_from_the_range_on() {
        assert!(!too_far(CATCH_RANGE_SQUARED - 1.0));
        assert!(too_far(CATCH_RANGE_SQUARED));
        assert!(too_far(CATCH_RANGE_SQUARED + 1.0));
    }

    /// The descriptors are the overlay's data at the original's addresses.
    #[test]
    fn the_descriptors_are_the_originals() {
        assert_eq!(CATCH_RANGE_SQUARED, 40000.0);
        assert_eq!(HOLD_BONE, 3);
        assert_eq!(OVERLAY, 307);
        assert_eq!(MILDRED_CUBE_DATA, kind_data(307, 0x8080_099C));
        assert_eq!(CUBE_DATA, kind_data(307, 0x8080_09E4));
    }
}
