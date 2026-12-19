//! `actors::hazards::gas_fog` (TU `overlays/ch/fog.c`, six functions): the gas fog, one actor kind that the maps of
//! the Quality Control, Canary Cave, Cheese Wedge, Clinker's Cavern and Hag 1 (and every other map) place; it drains
//! the player's air while it exists and draws a drifting fog layer over the screen.
//!
//! | Original | Rust |
//! |---|---|
//! | `chfog_entrypoint_0` | [`gas_fog_info`] (the descriptor) |
//! | `func_80800000_chfog` | [`fog_on_remove`] |
//! | `func_80800020_chfog` | [`fog_first_update`] |
//! | `func_80800174_chfog` | [`fog_draw`] (with `draw_companion`) |
//! | `func_8080032C_chfog` | [`fog_update`] (with [`drift`], [`camera_sway`] and [`follow_camera`]) |
//! | `func_808009F0_chfog` | [`fog_on_message`] |
//!
//! The first update records the camera's position, starts the drift and pushes the air-drain type of the map into
//! the air (`enter_water`; on the Quality Control only with the progress flag 0x1BD and a present main player, else
//! the fog deletes itself). The removal hook and the dismiss message pop the drain again (`leave_water`). Each frame
//! the fog drifts its two screen offsets randomly between -200 and 200 (the actor's position, x and y), pushes them
//! against the camera's motion, and in state 1 fades its alpha out over a timer. The draw draws a companion actor
//! first on two maps, then the fog's model under a fixed view, and restores the view.
//!
//! # Decisions
//!
//! * **Services.** The kind asks the rest of the game through [`FogServices`], one method per original callee that
//!   the oracle replaces by a stub (the family pattern of the sibling kinds); [`FogWorld`] bundles it with the actor
//!   world. bt_core's vector maths and `remap_clamped` run for real; the random draw and the timer's step are
//!   services because they read global state of the engine (the random stream, the frame's time).
//! * **The kind's block** is [`FogLocal`] (the local block, +0x18 to +0x37); the offsets are the actor's `position`
//!   x and y, the camera's last position its `rotation` (+0x44) and the camera's last angles its `target_pitch` and
//!   `target_yaw` (+0x50, +0x54), the names stage F's neutral fields keep. The state, the fade latch and the two
//!   flags the fog reads are private views of stage F's flag words (`fog_state`, `fading_armed`).
//! * **The companions' draw message.** On Canary Cave the original stores the frame's display list in the pointer
//!   register and sends the draw message to the companion; stage F's reply register has no display-list variant on
//!   main, so the two steps are the services [`FogServices::set_message_pointer`] and
//!   [`FogServices::send_to_marker`] (the world binds them when the variant exists, Q-4dL9-24).
//! * **No entry for the kind list.** The plan's `gas_fog_entry` and `hazard_kinds` have no framework item on main to
//!   bind to; the descriptor builder is the unit's only entry point.
//!
//! # Glitches kept (plan G21 to G23)
//!
//! * The horizontal damping tests "above 0.15 or below 0.15": the speed is damped unless it is exactly 0.15.
//! * The vertical fallback (no vertical camera motion) damps the horizontal speed by 0.3 under the same test.
//! * The drain is popped without a matching push (a Quality Control fog with the flag set but no main player, and
//!   after the dismiss message the removal pops again); the air's `leave_water` defines the effect.

use crate::actors::framework::animation::AnimationIndex;
use crate::actors::framework::array::{Actor, ActorIndex};
use crate::actors::framework::kind::{ActorId, ActorInfo};
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::messages::Message;
use crate::actors::framework::world::ActorWorld;
use crate::actors::player::PlayerSlot;
use crate::world::manager::MapId;
use crate::world::transit::map_exits::CK_CAULDRON_KEEP_HAG_1;
use bt_core::math::scalar::remap_clamped;
use bt_core::math::vec3::{Vec3, clear, copy, set, subtract};
use bt_render::gfx::display_list::DisplayList;

/// The Quality Control (`MAP_10D_GI_FLOOR_4_QUALITY_CONTROL`).
pub const QUALITY_CONTROL: MapId = MapId(0x10D);
/// Canary Cave (`MAP_DB_GGM_CANARY_CAVE`).
pub const CANARY_CAVE: MapId = MapId(0xDB);
/// Cheese Wedge (`MAP_138_CCL_CHEESE_WEDGE`).
pub const CHEESE_WEDGE: MapId = MapId(0x138);
/// Clinker's Cavern (`MAP_162_GI_CLINKERS_CAVERN`).
pub const CLINKERS_CAVERN: MapId = MapId(0x162);
/// Hag 1, the last fight.
pub const HAG_1: MapId = CK_CAULDRON_KEEP_HAG_1;

/// The companion the Quality Control fog draws first (a code constant).
pub const QUALITY_CONTROL_COMPANION: ActorId = ActorId(0x416);
/// The companion the Canary Cave fog draws first (a code constant).
pub const CANARY_CAVE_COMPANION: ActorId = ActorId(0x176);
/// The progress flag that lets the Quality Control fog stay.
pub const QUALITY_CONTROL_FLAG: i32 = 0x1BD;
/// The part selector's index the fog sets (the value depends on the map).
pub const FOG_PART: i32 = 3;
/// The bound of the drift's offsets.
pub const DRIFT_BOUND: f32 = 200.0;

/// The water types of the air's stack that the fog pushes.
const DRAIN_DEFAULT: i32 = 2;
const DRAIN_QUALITY_CONTROL: i32 = 4;
const DRAIN_CHEESE_WEDGE: i32 = 6;
const DRAIN_CLINKERS_CAVERN: i32 = 7;
const DRAIN_HAG_1: i32 = 8;
/// The animation index the fog starts on Clinker's Cavern and Hag 1.
const FOG_ANIMATION: AnimationIndex = AnimationIndex(2);
/// The fixed view's distance in front of the screen.
const VIEW_DISTANCE: f32 = 300.0;
/// The fixed view's pitch while the fog is drawn.
const VIEW_PITCH: f32 = -90.0;
/// The fog model's scale.
const FOG_SCALE: f32 = 0.2;
/// The seconds the fade's timer runs for in the original's remap.
const FADE_SECONDS: f32 = 8.0;
/// The chance of a direction reversal in a frame.
const REVERSE_CHANCE: f32 = 0.01;
/// The speed's limit, as the original tests it.
const SPEED_LIMIT: f32 = 0.15;
/// The speed's change in a frame while the drift builds up.
const SPEED_STEP: f32 = 0.05;
/// The camera's horizontal motion that counts (displacement) in a frame.
const SWAY_DISTANCE: f32 = 5.0;
/// The camera's vertical motion that counts in a frame.
const SWAY_VERTICAL: f32 = 2.5;

/// The local block's byte offsets (the actor's +0x18 plus these).
const DIRECTION_AT: usize = 0x00;
const CLEARED_24_AT: usize = 0x0C;
const SPEED_AT: usize = 0x10;
const TIMER_AT: usize = 0x1C;

/// The lifecycle bit the fog latches on the Quality Control and reads for the fade (`fading_armed`, P).
const FADING_ARMED_BIT: u32 = 19;

/// T34. The fog's local block (+0x18 of the actor, 0x20 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FogLocal {
    /// +0x18, +0x1C: the drift's direction on x and y, +1 or -1.
    pub direction: [f32; 2],
    /// +0x24: cleared on the Quality Control, never read.
    pub cleared_24: f32,
    /// +0x28: the drift's speed on x and y; z is cleared with them and not read.
    pub speed: Vec3,
    /// +0x34: the fade's timer.
    pub timer: f32,
}

impl FogLocal {
    /// Reads the block of an actor.
    pub fn of(actor: &Actor) -> Self {
        let word = |at: usize| -> f32 {
            f32::from_be_bytes(
                actor.local_raw()[at..at + 4]
                    .try_into()
                    .expect("four bytes"),
            )
        };
        FogLocal {
            direction: [word(DIRECTION_AT), word(DIRECTION_AT + 4)],
            cleared_24: word(CLEARED_24_AT),
            speed: Vec3::new(word(SPEED_AT), word(SPEED_AT + 4), word(SPEED_AT + 8)),
            timer: word(TIMER_AT),
        }
    }

    /// Stores the block into an actor (the bytes beside the words stay).
    pub fn store(&self, actor: &mut Actor) {
        let mut put = |at: usize, value: f32| {
            actor.local_raw_mut()[at..at + 4].copy_from_slice(&value.to_be_bytes());
        };
        put(DIRECTION_AT, self.direction[0]);
        put(DIRECTION_AT + 4, self.direction[1]);
        put(CLEARED_24_AT, self.cleared_24);
        put(SPEED_AT, self.speed.x);
        put(SPEED_AT + 4, self.speed.y);
        put(SPEED_AT + 8, self.speed.z);
        put(TIMER_AT, self.timer);
    }
}

/// T35. The camera's response in a frame (`move_dir`: 0, 1, -1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FogSway {
    /// No horizontal motion that counts.
    Still,
    /// `move_dir` 1: the fog is pushed to the left.
    Plus,
    /// `move_dir` -1: the fog is pushed to the right.
    Minus,
}

/// What the fog asks of the rest of the game, one method per original callee that the oracle replaces by a stub
/// (R-reach). The graphics list the draw works on is the hook's.
pub trait FogServices {
    /// `func_800EA05C`: the map the world is in.
    fn current_map(&mut self) -> MapId;
    /// `func_800CF2D4`: pushes an air-drain type into the air (4c's `enter_water`).
    fn enter_water(&mut self, water: i32);
    /// `func_800CF494`: pops the air-drain type (4c's `leave_water`).
    fn leave_water(&mut self);
    /// `func_800E3980`: the camera's position.
    fn camera_position(&mut self) -> Vec3;
    /// `func_800E3B50`: the camera's angles (pitch, yaw, roll).
    fn camera_angles(&mut self) -> Vec3;
    /// `func_800DA298`: whether a progress flag is set.
    fn progress_flag(&mut self, flag: i32) -> bool;
    /// `func_800FFAB0`: marks an actor for deletion.
    fn mark_for_deletion(&mut self, actor: ActorIndex);
    /// `func_800F54E4`: the main player's slot.
    fn main_player(&mut self) -> PlayerSlot;
    /// `func_800F6438`: whether the player is present.
    fn is_present(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F690C`: the player's flag 17 (the first-person family).
    fn has_flag_17(&mut self, player: PlayerSlot) -> bool;
    /// `func_80101FDC`: starts an animation of an actor.
    fn start_animation(&mut self, actor: ActorIndex, index: AnimationIndex);
    /// `_subaddiefade_entrypoint_2`: starts a fade in from alpha 0.
    fn start_fade_in(&mut self, actor: ActorIndex);
    /// `_subaddiefade_entrypoint_1`: sets the alpha (the low byte) and stops the fade.
    fn set_alpha_and_stop_fade(&mut self, actor: ActorIndex, alpha: i32);
    /// `_subaddiefade_entrypoint_3`: starts a fade out that deletes the actor.
    fn start_fade_out_and_delete(&mut self, actor: ActorIndex);
    /// `_subaddiefade_entrypoint_0`: the actor's alpha.
    fn actor_alpha(&mut self, actor: ActorIndex) -> u8;
    /// `func_800DC0C0`: the next random float from 0 up to 1.
    fn next_unit(&mut self) -> f32;
    /// `func_800D90A4`: counts a timer down by the frame's time; a timer that is not positive is set to 0. `true`
    /// when it ran out.
    fn step_timer_or_expire(&mut self, timer: &mut f32) -> bool;
    /// `_subaddiefind_entrypoint_2(id, 0)`: the first actor of an id.
    fn first_of_id(&mut self, id: ActorId) -> Option<ActorIndex>;
    /// `func_80101870`: sets an actor's standard draw with the frame's list.
    fn set_standard_draw(&mut self, actor: ActorIndex, gfx: &mut DisplayList);
    /// `func_80101074`: stores the frame's list in the pointer register.
    fn set_message_pointer(&mut self, gfx: &mut DisplayList);
    /// `func_8010114C`: sends a message to the actor of a marker.
    fn send_to_marker(&mut self, marker: Option<MarkerId>, message: Message, argument: i32);
    /// `func_800DF744`: sets an entry of the model's part selector.
    fn set_part_selector(&mut self, selector: i32, value: i32);
    /// `func_800E41CC`: saves the view.
    fn save_view(&mut self);
    /// `func_800E3BAC`: sets the view's position.
    fn set_view_position(&mut self, position: &Vec3);
    /// `func_800E3C30`: sets the view's rotation.
    fn set_view_rotation(&mut self, rotation: &Vec3);
    /// `func_800E3CE8`: rebuilds the view.
    fn rebuild_view(&mut self);
    /// `func_800E44FC`: loads the view's perspective into the list.
    fn load_perspective(&mut self, gfx: &mut DisplayList);
    /// `func_800DF410`: sets the environment's alpha.
    fn set_env_alpha(&mut self, alpha: i32);
    /// `func_800DF830`: sets the render mode.
    fn set_render_mode(&mut self, mode: i32);
    /// `func_8010347C`: prepares the model override of the marker's actor (the original returns the constant 0,
    /// which the draw passes on as no model).
    fn prepare_model_override(&mut self, marker: Option<MarkerId>);
    /// `func_800DE448`: draws the model prepared (the original's fourth argument is NULL).
    fn draw_model(&mut self, position: &Vec3, rotation: &Vec3, scale: f32);
    /// `func_800E4208`: restores the saved view.
    fn restore_view(&mut self);
}

/// What the fog's functions need of the world.
pub trait FogWorld: ActorWorld + FogServices {}

impl<W> FogWorld for W where W: ActorWorld + FogServices {}

/// The fog's state: the top six bits of the actor's territory word's low half (stage F's kind state).
fn fog_state(actor: &Actor) -> u32 {
    actor.territory.kind_state()
}

/// The fade latch the fog sets on the Quality Control and the fade reads (lifecycle bit 19).
fn fading_armed(actor: &Actor) -> bool {
    actor.lifecycle.0 >> FADING_ARMED_BIT & 1 != 0
}

/// F1. The fog's descriptor: the hooks of this unit (the descriptor's other words are the framework's and the
/// build's).
#[doc(alias = "chfog_entrypoint_0")]
#[doc(alias = "_chfog_entrypoint_0")]
pub fn gas_fog_info<W: FogWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(fog_update::<W>),
        draw: Some(fog_draw::<W>),
        on_remove: Some(fog_on_remove::<W>),
        first_update: Some(fog_first_update::<W>),
        on_message: Some(fog_on_message::<W>),
        ..ActorInfo::default()
    }
}

/// F2. The removal hook: pops the air-drain type. The original declares a parameter it never reads (K&R).
#[doc(alias = "func_80800000_chfog")]
pub fn fog_on_remove<W: FogServices>(world: &mut W, _actor: ActorIndex) {
    world.leave_water();
}

/// F3. The first update: records the camera's position, clears the drift, and pushes the map's air-drain type.
#[doc(alias = "func_80800020_chfog")]
pub fn fog_first_update<W: FogWorld>(world: &mut W, actor: ActorIndex) {
    let camera = world.camera_position();
    let mut local;
    {
        let this = world.actors_mut().get_mut(actor);
        copy(&mut this.rotation, &camera);
        clear(&mut this.position);
        local = FogLocal::of(this);
        clear(&mut local.speed);
        local.direction = [1.0, 1.0];
        local.store(this);
    }
    let map = world.current_map();
    if map == QUALITY_CONTROL {
        if !world.progress_flag(QUALITY_CONTROL_FLAG) {
            world.mark_for_deletion(actor);
        } else if world.actors().get(actor).presentation.overlay_resident() {
            let player = world.main_player();
            if world.is_present(player) {
                local.timer = 0.0;
                local.store(world.actors_mut().get_mut(actor));
                world.enter_water(DRAIN_QUALITY_CONTROL);
            }
        }
        let this = world.actors_mut().get_mut(actor);
        this.lifecycle.0 |= 1 << FADING_ARMED_BIT;
        local.cleared_24 = 0.0;
        local.store(this);
    } else if map == CHEESE_WEDGE {
        world.enter_water(DRAIN_CHEESE_WEDGE);
    } else if map == CLINKERS_CAVERN {
        world.start_animation(actor, FOG_ANIMATION);
        world.start_fade_in(actor);
        world.enter_water(DRAIN_CLINKERS_CAVERN);
    } else if map == HAG_1 {
        world.start_animation(actor, FOG_ANIMATION);
        world.start_fade_in(actor);
        world.enter_water(DRAIN_HAG_1);
        world
            .actors_mut()
            .get_mut(actor)
            .behaviour
            .set_in_snapshot(false);
    } else {
        world.enter_water(DRAIN_DEFAULT);
    }
}

/// F4a. The companion drawn before the fog on the maps that have one, and the part value the map selects.
fn draw_companion<W: FogWorld>(world: &mut W, gfx: &mut DisplayList) -> i32 {
    let map = world.current_map();
    if map == QUALITY_CONTROL {
        if let Some(companion) = world.first_of_id(QUALITY_CONTROL_COMPANION) {
            world.set_standard_draw(companion, gfx);
        }
        1
    } else if map == CANARY_CAVE {
        if let Some(companion) = world.first_of_id(CANARY_CAVE_COMPANION) {
            let marker = world.actors().get(companion).marker;
            world.set_message_pointer(gfx);
            world.send_to_marker(marker, Message::DRAW_NOW, 0);
        }
        1
    } else if map == CHEESE_WEDGE || map == CLINKERS_CAVERN {
        2
    } else if map == HAG_1 {
        3
    } else {
        1
    }
}

/// F4. The draw: the companion first (two maps), then the fog's model under a fixed view; the view is restored.
#[doc(alias = "func_80800174_chfog")]
pub fn fog_draw<W: FogWorld>(world: &mut W, actor: ActorIndex, gfx: &mut DisplayList) {
    let part = draw_companion(world, gfx);
    world.set_part_selector(FOG_PART, part);
    world.save_view();
    let mut view_position = Vec3::default();
    set(&mut view_position, 0.0, 0.0, VIEW_DISTANCE);
    let mut view_rotation = Vec3::default();
    clear(&mut view_rotation);
    world.set_view_position(&view_position);
    world.set_view_rotation(&view_rotation);
    world.rebuild_view();
    world.load_perspective(gfx);
    view_rotation.x = VIEW_PITCH;
    let alpha = world.actor_alpha(actor);
    world.set_env_alpha(i32::from(alpha));
    world.set_render_mode(0);
    let this = world.actors().get(actor);
    let (marker, position) = (this.marker, this.position);
    world.prepare_model_override(marker);
    world.draw_model(&position, &view_rotation, FOG_SCALE);
    world.restore_view();
    world.load_perspective(gfx);
}

/// F5a. The drift: the two random draws come first (both are taken every frame), then per axis a reversal when the
/// draw is below the chance, the speed's build-up, and the offset's step (a bound reverses the direction and does
/// not move the offset in that frame). The axes do not touch each other's values, so the original's order (both
/// reversals, both speeds, both offsets) and the per-axis order give the same result.
#[doc(alias = "func_8080032C_chfog")]
pub fn drift(local: &mut FogLocal, offsets: &mut [f32; 2], draws: [f32; 2]) {
    let [x, y] = offsets;
    drift_axis(&mut local.direction[0], &mut local.speed.x, x, draws[0]);
    drift_axis(&mut local.direction[1], &mut local.speed.y, y, draws[1]);
}

/// F5a. One axis of the drift.
fn drift_axis(direction: &mut f32, speed: &mut f32, offset: &mut f32, draw: f32) {
    if draw < REVERSE_CHANCE {
        *direction = -*direction;
    }
    if *direction == 1.0 {
        if *speed < SPEED_LIMIT {
            *speed += SPEED_STEP;
        }
    } else if *speed > -SPEED_LIMIT {
        *speed -= SPEED_STEP;
    }
    if *offset < -DRIFT_BOUND && *direction != 1.0 {
        *direction = 1.0;
    } else if *offset > DRIFT_BOUND && *direction != -1.0 {
        *direction = -1.0;
    } else {
        *offset += *speed;
    }
}

/// F5b. The camera's response: the camera's position, the sway from its displacement against the last position
/// (four yaw sectors; a border yaw matches none) or, in the first-person family, from the change of the angles, and
/// the vertical motion. Updates `target_pitch` and `target_yaw` of the actor in the first-person family only.
/// Returns the sway, the vertical motion and the camera's position (the next frame's last position).
#[doc(alias = "func_8080032C_chfog")]
pub fn camera_sway<W: FogWorld>(world: &mut W, actor: ActorIndex) -> (FogSway, f32, Vec3) {
    let angles = world.camera_angles();
    let (pitch, yaw) = (angles.x, angles.y);
    let position = world.camera_position();
    let mut delta = Vec3::default();
    subtract(&mut delta, &position, &world.actors().get(actor).rotation);
    let player = world.main_player();
    let mut sway = FogSway::Still;
    if !world.has_flag_17(player) {
        if yaw > 135.0 && yaw < 225.0 {
            sway = sector_sway(delta.x, false).unwrap_or(sway);
        }
        #[allow(clippy::manual_range_contains)] // a border yaw and NaN match no sector
        if yaw > 315.0 || yaw < 45.0 {
            sway = sector_sway(delta.x, true).unwrap_or(sway);
        }
        if yaw > 45.0 && yaw < 135.0 {
            sway = sector_sway(delta.z, false).unwrap_or(sway);
        }
        if yaw > 225.0 && yaw < 315.0 {
            sway = sector_sway(delta.z, true).unwrap_or(sway);
        }
    } else {
        let this = world.actors_mut().get_mut(actor);
        if this.target_yaw < yaw {
            sway = FogSway::Minus;
        }
        if this.target_yaw > yaw {
            sway = FogSway::Plus;
        }
        if this.target_pitch > pitch {
            delta.y = -SWAY_DISTANCE;
        }
        if this.target_pitch < pitch {
            delta.y = SWAY_DISTANCE;
        }
        this.target_yaw = yaw;
        this.target_pitch = pitch;
    }
    (sway, delta.y, position)
}

/// The sway a displacement along a sector's axis gives: a displacement beyond the distance either way pushes the
/// fog; `reversed` swaps the two directions (the sectors facing the other way).
fn sector_sway(motion: f32, reversed: bool) -> Option<FogSway> {
    let (low, high) = if reversed {
        (FogSway::Minus, FogSway::Plus)
    } else {
        (FogSway::Plus, FogSway::Minus)
    };
    if motion < -SWAY_DISTANCE {
        Some(low)
    } else if motion > SWAY_DISTANCE {
        Some(high)
    } else {
        None
    }
}

/// G21. The original's damping test: "above 0.15 or below 0.15", true unless the speed is exactly 0.15 (a NaN speed
/// matches neither side).
#[allow(clippy::double_comparisons)]
fn off_the_limit(speed: f32) -> bool {
    speed > SPEED_LIMIT || speed < SPEED_LIMIT
}

/// F5c. The camera's push on the drift: smooths the speeds toward the response speeds, otherwise damps them (the
/// glitches G21 and G22: the damping tests are "above 0.15 or below 0.15", and the vertical fallback damps the
/// horizontal speed).
#[doc(alias = "func_8080032C_chfog")]
pub fn follow_camera(local: &mut FogLocal, sway: FogSway, vertical: f32) {
    match sway {
        FogSway::Plus => {
            local.direction[0] = -1.0;
            local.speed.x += (-5.0 - local.speed.x) * 0.5;
        }
        FogSway::Minus => {
            local.direction[0] = 1.0;
            local.speed.x += (5.0 - local.speed.x) * 0.5;
        }
        FogSway::Still => {
            if off_the_limit(local.speed.x) {
                local.speed.x *= 0.8;
            }
        }
    }
    if vertical > SWAY_VERTICAL {
        local.direction[1] = -1.0;
        local.speed.y += (-2.0 - local.speed.y) * 0.5;
    } else if vertical < -SWAY_VERTICAL {
        local.direction[1] = 1.0;
        local.speed.y += (2.0 - local.speed.y) * 0.5;
    } else if off_the_limit(local.speed.x) {
        local.speed.x *= 0.3;
    }
}

/// F5. The update of each frame: the drift, the camera's push, and (state 1 with the latch) the fade.
#[doc(alias = "func_8080032C_chfog")]
pub fn fog_update<W: FogWorld>(world: &mut W, actor: ActorIndex) {
    let draws = [world.next_unit(), world.next_unit()];
    let this = world.actors().get(actor);
    let mut local = FogLocal::of(this);
    let mut offsets = [this.position.x, this.position.y];
    drift(&mut local, &mut offsets, draws);
    let (sway, vertical, position) = camera_sway(world, actor);
    {
        let this = world.actors_mut().get_mut(actor);
        this.position.x = offsets[0];
        this.position.y = offsets[1];
        copy(&mut this.rotation, &position);
    }
    follow_camera(&mut local, sway, vertical);
    let this = world.actors().get(actor);
    if fog_state(this) == 1 && fading_armed(this) && !world.step_timer_or_expire(&mut local.timer) {
        let alpha = remap_clamped(local.timer, 0.0, FADE_SECONDS, 255.0, 0.0);
        local.store(world.actors_mut().get_mut(actor));
        world.set_alpha_and_stop_fade(actor, alpha as i32);
    } else {
        local.store(world.actors_mut().get_mut(actor));
    }
}

/// F6. The message hook: the dismiss message fades the fog out, deletes it and pops the drain (and answers 1);
/// every other message answers 0.
#[doc(alias = "func_808009F0_chfog")]
pub fn fog_on_message<W: FogWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    if message == Message::DISMISS {
        world.start_fade_out_and_delete(actor);
        world.leave_water();
        1
    } else {
        0
    }
}

#[cfg(test)]
mod tests;
