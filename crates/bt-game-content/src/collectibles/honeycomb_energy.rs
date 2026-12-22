//! The honeycomb energy kinds (`overlays/ch/honey.c`, overlay `chhoney`, 16 functions): the placed
//! honeycomb and the two honey drops. A touched placed honeycomb refills the player's health; a
//! touched drop shows first-time texts once, locks the player and runs the health display: the first
//! kind rolls the shown health at random, the second counts it up, until the timer or a button ends
//! it; the display then blinks ten times and counts from 0 up to the player's health. The number of
//! live drops is capped at ten: the eleventh sparkles the oldest one away.
//!
//! | Original | Rust |
//! |---|---|
//! | `chhoney_entrypoint_0` to `_2` | [`placed_honeycomb_entry`], [`honey_drop_entry`], [`big_honey_drop_entry`] (and their `_info`) |
//! | `func_80800000_chhoney` | [`step_for_level`] |
//! | `func_808000C4_chhoney` | [`enter`] |
//! | `func_80800244_chhoney` | [`first_update`] |
//! | `func_80800328_chhoney` | [`collect`] |
//! | `func_8080046C_chhoney` | [`on_message`] |
//! | `func_80800634_chhoney` | [`on_remove`] |
//! | `func_80800688_chhoney` | [`cap`] |
//! | `func_80800754_chhoney` | [`twinkle`] |
//! | `func_80800870_chhoney` | [`tick`] |
//! | `func_808008F8_chhoney` | [`roll`] |
//! | `func_808009BC_chhoney` | [`count_up`] |
//! | `func_80800A5C_chhoney` | [`update`] |
//! | `func_80800EB0_chhoney` | [`lifetime_over`] |
//!
//! # Equivalence decisions
//!
//! - **The live drops.** The counter `D_80127194` lives in [`HoneycombEnergy`]; the framework's
//!   `free` resets it through `HoneyDropsWorld::reset_honey_drops` (stage F's `honey_drops` is gone).
//! - **\[D\] The roll's second argument.** `func_808008F8_chhoney`'s second float argument is not used;
//!   the port has none.
//! - **\[A\] The redraw loop.** The roll draws until the new health differs from the shown one: it ends
//!   while the range holds two values (a drop is collected only while the player has health, the
//!   state 1's collidable switch).
//! - **\[A\] The cap.** The caller is live, so at least one drop is found; the oldest is the one with
//!   the smallest spawn time that is not later than now and still visible, ties going to the later one
//!   in the list; none visible gives the first found.
//! - **\[O\] Twinkles of a model without the bone.** The original leaves the point unwritten (stack
//!   garbage) and twinkles anyway; the port skips the twinkle.
//! - **The kind's views.** The variant is the presentation's kind index (0 the placed honeycomb, 1 the
//!   rolling drop, 2 the counting one); the spawn time is the target yaw's word; lifecycle bit 20
//!   (`kind_latch`) says the actor uses the shared slot 2, bit 19 (`kind_latch_2`) that it holds the
//!   shared animation; the presentation's bit 3 (`bounces`) picks the shared slot of the drop's kind,
//!   bit 5 (`overlay_resident`) is "disabled"; the ids' bits 8..0 hold the health the count ends at.

pub mod shared;
#[cfg(test)]
mod tests;

use bt_core::math::scalar::remap_clamped;
use bt_core::math::vec3::add_assign_direction;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::animation::shared::SharedAnimation;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::deferred::{float_of_word, word_of};
use bt_game_core::actors::framework::flags::FadeState;
use bt_game_core::actors::framework::kind::{ActorId, ActorInfo};
use bt_game_core::actors::framework::kit::find::actors_of_ids;
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::world::{AssetRef, SoundScriptRef};
use bt_game_core::actors::framework::{KindEntry, KindState, local_mut};
use bt_game_core::subsystems::progress::GameFlag;
use bt_render::gfx::display_list::DisplayList;

use self::shared::HoneyServices;
use super::pickups::shared::kind_entry;

/// The overlay `chhoney`'s place in the overlay table.
const OVERLAY: u16 = 424;

/// The actor ids of the three kinds.
pub const PLACED_HONEYCOMB: ActorId = ActorId(0x229);
pub const HONEY_DROP: ActorId = ActorId(0x196);
pub const BIG_HONEY_DROP: ActorId = ActorId(0x197);

/// Where the descriptors lie (`D_80801048_chhoney`, `D_80801090_chhoney`, `D_808010D8_chhoney`).
const DESCRIPTORS: [u32; 3] = [0x8080_1048, 0x8080_1090, 0x8080_10D8];

/// The marker kinds of the three kinds.
const PLACED_MARKER_KIND: u32 = 0x55;
const ROLL_MARKER_KIND: u32 = 0x22B;
const COUNT_MARKER_KIND: u32 = 0x22C;

/// The variants (the presentation's kind index): the placed honeycomb, the rolling drop, the counting drop.
const PLACED: u32 = 0;
const ROLL: u32 = 1;
const COUNT: u32 = 2;

/// The states of the kinds (the animation the actor plays).
mod state {
    /// Waiting to be touched.
    pub const WAITING: u32 = 1;
    /// The rolling health display, running.
    pub const ROLLING: u32 = 2;
    /// The counting health display, running.
    pub const COUNTING: u32 = 3;
    /// Counting the health up to the player's, after the blinks.
    pub const REFILLING: u32 = 4;
    /// Blinking, the display on.
    pub const BLINK_ON: u32 = 5;
    /// Blinking, the display off.
    pub const BLINK_OFF: u32 = 6;
    /// The rolling drop's first-time text.
    pub const ROLL_TEXT: u32 = 7;
    /// The counting drop's first-time text.
    pub const COUNT_TEXT: u32 = 8;
}

/// The dialogs of the first-time texts, the options they are started with.
const ROLL_DIALOG: u32 = 0xCE6;
const COUNT_DIALOG: u32 = 0xCE7;
const DIALOG_OPTIONS: u32 = 12;

/// The flags: the first-time texts of the drops (set when seen), the collidable switch, and the topic the placed
/// honeycomb's delayed text is.
const ROLL_SEEN: GameFlag = GameFlag(0x40D);
const COUNT_SEEN: GameFlag = GameFlag(0x40E);
const COLLIDABLE_FLAG: GameFlag = GameFlag(0x64C);
const PLACED_TEXT: GameFlag = GameFlag(0x2F);
const PLACED_TEXT_DELAY: f32 = 0.75;

/// The tracks of the three collections and the placed one's.
const PLACED_TRACK: i32 = 8;
const COUNT_TRACK: i32 = 0x81;
const ROLL_TRACK: i32 = 0x80;

/// The drop's life in seconds, its scale, the sparkle of a collection, and the cap's sparkle.
const LIFETIME: f32 = 20.0;
const SCALE: f32 = 0.5;
const COLLECT_SPARKLE: i32 = 1;
const CAP_SPARKLE: i32 = 0;

/// The drops that may be live at once: the eleventh removes the oldest.
const MAX_LIVE_DROPS: i32 = 11;
/// How many actors the cap looks at.
const FIND_LIMIT: usize = 14;

/// The hit sources the kinds ignore, and the shared slots of the two drop kinds.
const IGNORED_HIT_SOURCES: u32 = 0x44;
const SLOT_OF_BOUNCING: SharedAnimation = SharedAnimation(2);
const SLOT_OF_OTHER: SharedAnimation = SharedAnimation(3);

/// The HUD timer and its time, display mode and the slot the display's option is set on.
const HUD_TIMER: i32 = 6;
const HUD_TIME: f32 = 10.0;
const HUD_DISPLAY: i32 = 10;
const HUD_SLOT: i32 = 0;
const CONTROL_LOCKED: i32 = 2;
const CONTROL_FREE: i32 = 0;
/// The pad and the button that end the display early.
const PAD: i32 = 0;
const SKIP_BUTTON: i32 = 1;
/// The distance within which a drop shows the health display.
const SHOW_DISTANCE: u32 = 500;

/// The blinks of the display before it counts, and the time of each phase of a blink and of a count step.
const BLINKS: f32 = 10.0;
const BLINK_PHASE: f32 = 0.2;
const BLINK_SPEED: f32 = 4.0;
const COUNT_STEP: f32 = 0.2;
const REFILL_SOUND: i32 = 0x66C;
const REFILL_VOLUME: i32 = 0x3E80;
/// The seconds between two ticks of the roll, the pitch's range over the health.
const TICK_TIME: f32 = 0.1;
const LOW_PITCH: f32 = 0.8;
const HIGH_PITCH: f32 = 1.5;
const LOW_HEALTH: f32 = 1.0;
const HIGH_HEALTH: f32 = 10.0;

/// The twinkles: tries a frame, the chance of each, the bone they start at and how far out they go.
const TWINKLE_TRIES: usize = 4;
const TWINKLE_CHANCE: f32 = 0.03;
const TWINKLE_BONE: i32 = 1;
const TWINKLE_DISTANCE: f32 = 50.0;

/// The honeycomb energy's state: how many drops are live (`D_80127194`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HoneycombEnergy {
    /// The live drops, the placed honeycomb included.
    pub live_drops: i32,
}

/// The honeycomb energy's ROM content.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HoneycombEnergyData {
    /// The actor ids the cap looks for (`D_80801020_chhoney`, without its -1 end).
    pub found_ids: [ActorId; 3],
    /// The sound script of the roll's tick (`D_80801028_chhoney`).
    pub tick_sound: SoundScriptRef,
    /// The sound script of the blinks' loop (`D_80801038_chhoney`).
    pub loop_sound: SoundScriptRef,
}

impl Default for HoneycombEnergyData {
    fn default() -> Self {
        HoneycombEnergyData {
            found_ids: [ActorId(0); 3],
            tick_sound: SoundScriptRef::default(),
            loop_sound: SoundScriptRef::default(),
        }
    }
}

/// The state of a drop in its local block: words 3 to 6.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HoneyDrop {
    /// Word 3: how many blinks have run.
    pub blinks: f32,
    /// Word 4: the time the drop has left to be taken.
    pub lifetime: f32,
    /// Word 5: the time between two steps of the roll or the count.
    pub step: f32,
    /// Word 6: the time until the roll's next tick.
    pub tick: f32,
}

impl KindState for HoneyDrop {}

/// `func_80800000_chhoney`: the step time of a drop in the level, in seconds: the display runs quicker in
/// the later levels (levels 15, 16 and 18 to 26; 0 for the others).
#[doc(alias = "func_80800000_chhoney")]
pub fn step_for_level(level: u8) -> f32 {
    match level {
        19 => 1.0,
        16 | 26 => 0.7999878,
        15 => 0.59999084,
        18 => 0.3999939,
        20 => 0.2999878,
        21 => 0.19999695,
        22 => 0.099990845,
        23 => 0.07499695,
        24 | 25 => 0.049987793,
        _ => 0.0,
    }
}

/// The marker kind of the actor's marker (`unk24 >> 22`).
///
/// # Panics
///
/// If the actor has no marker.
fn marker_kind<W: HoneyServices>(world: &W, actor: ActorIndex) -> u32 {
    let marker = world
        .actors()
        .get(actor)
        .marker
        .expect("honey: an actor without a marker");
    world.markers().get(marker).packed.kind()
}

/// The shared slot of an actor by its presentation's bit 3.
fn slot_of<W: HoneyServices>(world: &W, actor: ActorIndex) -> SharedAnimation {
    if world.actors().get(actor).presentation.bounces() {
        SLOT_OF_BOUNCING
    } else {
        SLOT_OF_OTHER
    }
}

/// `func_808000C4_chhoney`: enters a state and does its entry actions: the first-time texts of the two
/// states 7 and 8; the display's start (the player locked, the HUD timer, the step as the time) for 2 and 3;
/// the blinks' start for 5 and 6; the refill's start (the shown health kept, the display emptied) for 4.
///
/// # Panics
///
/// If the actor has no marker (the text of the states 7 and 8).
#[doc(alias = "func_808000C4_chhoney")]
pub fn enter<W: HoneyServices>(world: &mut W, actor: ActorIndex, state: u32) {
    let before = world.actors().get(actor).territory.kind_state();
    if before == state::ROLLING || before == state::COUNTING {
        local_mut::<W, HoneyDrop>(world, actor).blinks = 0.0;
    }
    world.start_state(actor, AnimationIndex(state));
    let (marker, position) = {
        let this = world.actors().get(actor);
        (this.marker, this.position)
    };
    match world.actors().get(actor).territory.kind_state() {
        state::ROLL_TEXT => {
            world.start_talk(marker, ROLL_DIALOG, DIALOG_OPTIONS, Some(&position), 0)
        }
        state::COUNT_TEXT => {
            world.start_talk(marker, COUNT_DIALOG, DIALOG_OPTIONS, Some(&position), 0)
        }
        state::ROLLING | state::COUNTING => {
            world.set_main_control_lock(CONTROL_LOCKED);
            world.start_timer(HUD_TIMER, HUD_TIME, HUD_DISPLAY);
            world.enable_timer(HUD_TIMER, true);
            world.set_hud_extra(HUD_SLOT, 1);
            let step = local_mut::<W, HoneyDrop>(world, actor).step;
            world.actors_mut().get_mut(actor).timer = step;
        }
        state::BLINK_ON | state::BLINK_OFF => world.actors_mut().get_mut(actor).timer = 0.0,
        state::REFILLING => {
            world.set_hud_extra(HUD_SLOT, 0);
            let shown = world.shown_health();
            world
                .actors_mut()
                .get_mut(actor)
                .ids
                .set_kind_value(shown as u32);
            world.set_shown_health(0);
            world.actors_mut().get_mut(actor).timer = COUNT_STEP;
        }
        _ => {}
    }
}

/// `func_80800244_chhoney`: the first update: the spawn time, the life of 20 seconds, the activity radius,
/// the scale, the variant of the marker (the drops' step time of the level too) and the collidable switch.
///
/// # Panics
///
/// If the actor has no marker.
#[doc(alias = "func_80800244_chhoney")]
pub fn first_update<W: HoneyServices>(world: &mut W, actor: ActorIndex) {
    let frames = world.frame_count();
    let disabled = world.actors().get(actor).presentation.overlay_resident();
    {
        let this = world.actors_mut().get_mut(actor);
        this.target_yaw = float_of_word(frames);
    }
    local_mut::<W, HoneyDrop>(world, actor).lifetime = LIFETIME;
    world.reset_activity_radius(actor, !disabled);
    world.actors_mut().get_mut(actor).set_scale(SCALE);
    match marker_kind(world, actor) {
        PLACED_MARKER_KIND => world
            .actors_mut()
            .get_mut(actor)
            .presentation
            .set_kind_index(PLACED),
        COUNT_MARKER_KIND => {
            world
                .actors_mut()
                .get_mut(actor)
                .presentation
                .set_kind_index(COUNT);
            let level = world.current_level();
            local_mut::<W, HoneyDrop>(world, actor).step = step_for_level(level.0);
        }
        ROLL_MARKER_KIND => {
            world
                .actors_mut()
                .get_mut(actor)
                .presentation
                .set_kind_index(ROLL);
            let level = world.current_level();
            local_mut::<W, HoneyDrop>(world, actor).step = step_for_level(level.0);
        }
        _ => {}
    }
    let on = world.flag_is_set(COLLIDABLE_FLAG);
    world.set_collidable(actor, on);
}

/// `func_80800328_chhoney`: a touch by a player that may collect: the placed honeycomb refills the
/// health, plays its track and goes after a delayed first-time text; a drop plays its track and enters
/// the first-time text's state the first time, the display's state later; then the sparkle, and the actor
/// is not collidable, not there and has no blob shadow (the deleted honeycomb included).
#[doc(alias = "func_80800328_chhoney")]
pub fn collect<W: HoneyServices>(world: &mut W, actor: ActorIndex, toucher: MarkerId) {
    let player = world.markers().get(toucher).player();
    if !world.state_lacks_trait_200000(player) {
        return;
    }
    match world.actors().get(actor).presentation.kind_index() {
        PLACED => {
            world.first_time_dialog_later(PLACED_TEXT_DELAY, PLACED_TEXT);
            world.refill_health();
            world.start_track(PLACED_TRACK);
            world.mark_for_deletion(actor);
        }
        COUNT => {
            world.start_track(COUNT_TRACK);
            if !world.replace_progress_flag(COUNT_SEEN, true) {
                enter(world, actor, state::COUNT_TEXT);
            } else {
                enter(world, actor, state::COUNTING);
            }
        }
        ROLL => {
            world.start_track(ROLL_TRACK);
            if !world.replace_progress_flag(ROLL_SEEN, true) {
                enter(world, actor, state::ROLL_TEXT);
            } else {
                enter(world, actor, state::ROLLING);
            }
        }
        _ => {}
    }
    let position = world.actors().get(actor).position;
    world.sparkle(&position, COLLECT_SPARKLE);
    world.set_collidable(actor, false);
    let this = world.actors_mut().get_mut(actor);
    this.lifecycle.set_visible(false);
    this.behaviour.set_has_blob_shadow(false);
}

/// `func_8080046C_chhoney`: the message hook: a touch (the fade stops first), the reply of the first-time
/// text (it starts the display), the pre-draw (the shared animation of the drop's slot, the variant's model
/// part), the activation (the shared slot, the cap) and the order about hits.
///
/// # Panics
///
/// On a touch by no marker, and as the marker kind lookup and the cap do.
#[doc(alias = "func_8080046C_chhoney")]
pub fn on_message<W: HoneyServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::TOUCHED => {
            world
                .actors_mut()
                .get_mut(actor)
                .presentation
                .set_fade_state(FadeState::None);
            let toucher = bt_game_core::actors::framework::deferred::word_marker(argument as u32)
                .expect("honey: touched by no marker");
            collect(world, actor, toucher);
        }
        Message::DIALOG_ENDED => match (argument >> 16) as i16 {
            0xCE6 => enter(world, actor, state::ROLLING),
            0xCE7 => enter(world, actor, state::COUNTING),
            _ => {}
        },
        Message::PRE_DRAW => {
            let slot = slot_of(world, actor);
            world.apply_shared(actor, slot, AssetRef(argument as u32));
            if marker_kind(world, actor) != PLACED_MARKER_KIND {
                let variant = world.actors().get(actor).presentation.kind_index();
                world.set_part_selector(3, variant as i32);
            }
        }
        Message::ACTIVATED => {
            let bounces = world.actors().get(actor).presentation.bounces();
            let this = world.actors_mut().get_mut(actor);
            this.lifecycle.set_kind_latch_2(false);
            this.lifecycle.set_kind_latch(!bounces);
            this.lifecycle.set_ignored_hit_sources(IGNORED_HIT_SOURCES);
            if matches!(
                marker_kind(world, actor),
                PLACED_MARKER_KIND | ROLL_MARKER_KIND | COUNT_MARKER_KIND
            ) && !world.actors().get(actor).presentation.overlay_resident()
            {
                let drops = &mut world.content_mut().collectibles.honey_drops.live_drops;
                *drops += 1;
                if *drops >= MAX_LIVE_DROPS {
                    cap(world, actor);
                }
            }
        }
        _ => return 0,
    }
    1
}

/// `func_80800634_chhoney`: the removal: one live drop less (a disabled one too), and the shared animation
/// the actor holds is released.
#[doc(alias = "func_80800634_chhoney")]
pub fn on_remove<W: HoneyServices>(world: &mut W, actor: ActorIndex) {
    world.content_mut().collectibles.honey_drops.live_drops -= 1;
    let this = world.actors().get(actor);
    if this.lifecycle.kind_latch_2() {
        let slot = if this.lifecycle.kind_latch() {
            SLOT_OF_BOUNCING
        } else {
            SLOT_OF_OTHER
        };
        world.release_shared(slot);
    }
}

/// `func_80800688_chhoney`: too many live drops: the oldest visible one other than `current` (the one
/// with the smallest spawn time not after now; a tie goes to the later one in the list), or the first
/// found if none qualifies, sparkles and is removed.
///
/// # Panics
///
/// If no drop is found (the caller is live, so one is).
#[doc(alias = "func_80800688_chhoney")]
pub fn cap<W: HoneyServices>(world: &mut W, current: ActorIndex) {
    let mut oldest = world.frame_count();
    let ids = world
        .content()
        .collectibles
        .honeycomb_energy
        .found_ids
        .map(|id| id.0 as i16);
    let found = actors_of_ids(world.framework(), &ids, FIND_LIMIT);
    let mut target = None;
    for &other in &found {
        if other == current {
            continue;
        }
        let this = world.actors().get(other);
        let spawn = word_of(this.target_yaw);
        if spawn <= oldest && this.lifecycle.visible() {
            target = Some(other);
            oldest = spawn;
        }
    }
    let target = target.unwrap_or_else(|| *found.first().expect("honey: no drop found"));
    let this = world.actors().get(target);
    let (position, marker) = (
        this.position,
        this.marker.expect("honey: an actor without a marker"),
    );
    world.sparkle(&position, CAP_SPARKLE);
    world.mark_marker_for_deletion(marker);
}

/// `func_80800754_chhoney`: the twinkles of a drop that is on screen: four tries a frame, each with a
/// chance of 3 %, of a twinkle at a random direction 50 units from the model's bone 1.
///
/// # Panics
///
/// If the actor has no marker.
#[doc(alias = "func_80800754_chhoney")]
pub fn twinkle<W: HoneyServices>(world: &mut W, actor: ActorIndex) {
    if !matches!(
        marker_kind(world, actor),
        ROLL_MARKER_KIND | COUNT_MARKER_KIND
    ) || !world.actors().get(actor).activity.drawn_this_frame()
    {
        return;
    }
    for _ in 0..TWINKLE_TRIES {
        if world.chance(TWINKLE_CHANCE) {
            let point = world.bone_position(actor, TWINKLE_BONE);
            let pitch = world.next_float_in(0.0, 360.0);
            let yaw = world.next_float_in(0.0, 360.0);
            if let Some(mut point) = point {
                add_assign_direction(&mut point, pitch, yaw, TWINKLE_DISTANCE);
                world.spawn_gold_twinkle(&point);
            }
        }
    }
}

/// `func_80800870_chhoney`: the roll's tick: once the tick time is out, the pitch follows the health, the tick
/// sounds and the time restarts.
#[doc(alias = "func_80800870_chhoney")]
pub fn tick<W: HoneyServices>(world: &mut W, actor: ActorIndex, health: i32) {
    if local_mut::<W, HoneyDrop>(world, actor).tick <= 0.0 {
        let pitch = remap_clamped(
            health as f32,
            LOW_HEALTH,
            HIGH_HEALTH,
            LOW_PITCH,
            HIGH_PITCH,
        );
        world.set_default_pitch(pitch);
        let position = world.actors().get(actor).position;
        let sound = world.content().collectibles.honeycomb_energy.tick_sound;
        world.play_one_shot(actor, &position, sound);
        local_mut::<W, HoneyDrop>(world, actor).tick = TICK_TIME;
    }
}

/// Counts the actor's timer and the tick time down by the frame time; whether the timer is out.
fn count_down<W: HoneyServices>(world: &mut W, actor: ActorIndex) -> bool {
    let delta = world.frame_delta();
    world.actors_mut().get_mut(actor).timer -= delta;
    local_mut::<W, HoneyDrop>(world, actor).tick -= delta;
    world.actors().get(actor).timer <= 0.0
}

/// Starts the next step of the roll or the count: the timer is the step time.
fn restart_step<W: HoneyServices>(world: &mut W, actor: ActorIndex) {
    let step = local_mut::<W, HoneyDrop>(world, actor).step;
    world.actors_mut().get_mut(actor).timer = step;
}

/// `func_808008F8_chhoney`: the roll: when the step time is out, the shown health is a random one between 1
/// and the largest health, different from the one shown, with a tick.
#[doc(alias = "func_808008F8_chhoney")]
pub fn roll<W: HoneyServices>(world: &mut W, actor: ActorIndex) {
    if count_down(world, actor) {
        let largest = world.max_health() + 1;
        let shown = world.shown_health();
        let mut health = world.next_int_in(1, largest);
        while health == shown {
            health = world.next_int_in(1, largest);
        }
        world.set_shown_health(health);
        tick(world, actor, health);
        restart_step(world, actor);
    }
}

/// `func_808009BC_chhoney`: the count: when the step time is out, the shown health goes up by one, back to 1
/// after the largest, with a tick.
#[doc(alias = "func_808009BC_chhoney")]
pub fn count_up<W: HoneyServices>(world: &mut W, actor: ActorIndex) {
    if count_down(world, actor) {
        let mut health = world.shown_health() + 1;
        if world.max_health() < health {
            health = 1;
        }
        world.set_shown_health(health);
        tick(world, actor, health);
        restart_step(world, actor);
    }
}

/// `func_80800EB0_chhoney`: the drop's life: a drop that is not disabled or going, on a map without the option 2,
/// counts its life down and fades out and is deleted when it is out; whether it started to.
#[doc(alias = "func_80800EB0_chhoney")]
pub fn lifetime_over<W: HoneyServices>(world: &mut W, actor: ActorIndex) -> bool {
    let this = world.actors().get(actor);
    if this.presentation.overlay_resident() || this.lifecycle.pending_delete() {
        return false;
    }
    if world.map_has(2) {
        return false;
    }
    let mut lifetime = local_mut::<W, HoneyDrop>(world, actor).lifetime;
    let ran_out = world.step_timer(&mut lifetime);
    local_mut::<W, HoneyDrop>(world, actor).lifetime = lifetime;
    if ran_out && world.actors().get(actor).lifecycle.visible() {
        world
            .actors_mut()
            .get_mut(actor)
            .start_fade_out_and_delete();
        return true;
    }
    false
}

/// Ends the display when the button is held (the HUD timer stops) or the HUD timer runs out: the blinks start.
fn end_display<W: HoneyServices>(world: &mut W, actor: ActorIndex) {
    if world.skip_allowed() && world.hold_frames(PAD, SKIP_BUTTON) != 0 {
        world.enable_timer(HUD_TIMER, false);
        enter(world, actor, state::BLINK_ON);
        return;
    }
    if world.timer_expired(HUD_TIMER) {
        enter(world, actor, state::BLINK_ON);
    }
}

/// `func_80800A5C_chhoney`: the update: the life; the shared animation follows the slot bit; then by state:
/// waiting (collidable while the player has health; a drop near the player shows the health display;
/// twinkles), the texts (the display), the roll and the count (until the timer or the button), the
/// blinks (ten, with the loop sound) and the refill (the health counts up to the player's).
#[doc(alias = "func_80800A5C_chhoney")]
pub fn update<W: HoneyServices>(world: &mut W, actor: ActorIndex) {
    lifetime_over(world, actor);
    let (latch, bounces, held) = {
        let this = world.actors().get(actor);
        (
            this.lifecycle.kind_latch(),
            this.presentation.bounces(),
            this.lifecycle.kind_latch_2(),
        )
    };
    if latch != bounces {
        let (release, acquire) = if bounces {
            (SLOT_OF_OTHER, SLOT_OF_BOUNCING)
        } else {
            (SLOT_OF_BOUNCING, SLOT_OF_OTHER)
        };
        if held {
            world.release_shared(release);
        }
        world.acquire_shared(acquire);
        let this = world.actors_mut().get_mut(actor);
        this.lifecycle.set_kind_latch(bounces);
        this.lifecycle.set_kind_latch_2(true);
    }
    let delta = world.frame_delta();
    let max_health = world.max_health();
    match world.actors().get(actor).territory.kind_state() {
        state::WAITING => {
            world.set_collidable(actor, max_health != 0);
            if matches!(
                marker_kind(world, actor),
                ROLL_MARKER_KIND | COUNT_MARKER_KIND
            ) {
                let position = world.actors().get(actor).position;
                if world.player_within(&position, SHOW_DISTANCE) && max_health != 0 {
                    world.show_health_display(true);
                }
            }
            twinkle(world, actor);
        }
        state::ROLL_TEXT | state::COUNT_TEXT => world.show_health_display(true),
        state::ROLLING => {
            world.show_health_display(true);
            roll(world, actor);
            end_display(world, actor);
        }
        state::COUNTING => {
            world.show_health_display(true);
            count_up(world, actor);
            end_display(world, actor);
        }
        state::BLINK_ON => {
            world.show_health_display(true);
            world.set_hud_extra(HUD_SLOT, 1);
            world.actors_mut().get_mut(actor).timer += delta * BLINK_SPEED;
            if BLINK_PHASE < world.actors().get(actor).timer {
                let blinks = {
                    let drop = local_mut::<W, HoneyDrop>(world, actor);
                    drop.blinks += 1.0;
                    drop.blinks
                };
                if BLINKS < blinks {
                    enter(world, actor, state::REFILLING);
                } else {
                    enter(world, actor, state::BLINK_OFF);
                }
            }
            blink_loop(world, actor);
        }
        state::BLINK_OFF => {
            world.show_health_display(true);
            world.set_hud_extra(HUD_SLOT, 2);
            world.actors_mut().get_mut(actor).timer += delta * BLINK_SPEED;
            if BLINK_PHASE < world.actors().get(actor).timer {
                enter(world, actor, state::BLINK_ON);
            }
            blink_loop(world, actor);
        }
        state::REFILLING => {
            world.show_health_display(true);
            let delta = world.frame_delta();
            let this = world.actors_mut().get_mut(actor);
            this.timer -= delta;
            if this.timer <= 0.0 {
                let health = world.shown_health();
                world.actors_mut().get_mut(actor).timer = COUNT_STEP;
                let health = health + 1;
                let pitch = remap_clamped(
                    health as f32,
                    LOW_HEALTH,
                    HIGH_HEALTH,
                    LOW_PITCH,
                    HIGH_PITCH,
                );
                world.play_with_pitch_and_volume(REFILL_SOUND, pitch, REFILL_VOLUME);
                world.set_shown_health(health);
                if health as u32 == world.actors().get(actor).ids.kind_value() {
                    world.set_main_control_lock(CONTROL_FREE);
                    world.mark_for_deletion(actor);
                }
            }
        }
        _ => {}
    }
}

/// The loop sound of the blinks at the actor's position.
fn blink_loop<W: HoneyServices>(world: &mut W, actor: ActorIndex) {
    let position = world.actors().get(actor).position;
    let sound = world.content().collectibles.honeycomb_energy.loop_sound;
    world.update_loop_sound(actor, &position, true, sound);
}

/// The draw of the kinds: the draw that sets itself up by message (`func_801018A4`).
fn draw<W: HoneyServices>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    world.draw_with_message_setup(actor, list);
}

/// The path follower, the kinds' second update (`func_80105834`).
fn follow_path<W: HoneyServices>(world: &mut W, actor: ActorIndex) {
    world.follow_path(actor);
}

/// The hooks of the three kinds' descriptors: they differ in the actor id only.
fn honey_info_of<W: HoneyServices>(actor_id: ActorId) -> ActorInfo<W> {
    ActorInfo {
        actor_id,
        first_update: Some(first_update::<W>),
        update: Some(update::<W>),
        alternative_update: Some(follow_path::<W>),
        draw: Some(draw::<W>),
        on_remove: Some(on_remove::<W>),
        on_message: Some(on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The descriptor of the placed honeycomb.
pub fn placed_honeycomb_info<W: HoneyServices>() -> ActorInfo<W> {
    honey_info_of(PLACED_HONEYCOMB)
}

/// The descriptor of the rolling honey drop.
pub fn honey_drop_info<W: HoneyServices>() -> ActorInfo<W> {
    honey_info_of(HONEY_DROP)
}

/// The descriptor of the counting honey drop.
pub fn big_honey_drop_info<W: HoneyServices>() -> ActorInfo<W> {
    honey_info_of(BIG_HONEY_DROP)
}

/// `chhoney_entrypoint_0`: the placed honeycomb's entry.
#[doc(alias = "chhoney_entrypoint_0")]
pub fn placed_honeycomb_entry<W: HoneyServices>() -> KindEntry<W> {
    kind_entry(OVERLAY, DESCRIPTORS[0], placed_honeycomb_info::<W>)
}

/// `chhoney_entrypoint_1`: the rolling honey drop's entry.
#[doc(alias = "chhoney_entrypoint_1")]
pub fn honey_drop_entry<W: HoneyServices>() -> KindEntry<W> {
    kind_entry(OVERLAY, DESCRIPTORS[1], honey_drop_info::<W>)
}

/// `chhoney_entrypoint_2`: the counting honey drop's entry.
#[doc(alias = "chhoney_entrypoint_2")]
pub fn big_honey_drop_entry<W: HoneyServices>() -> KindEntry<W> {
    kind_entry(OVERLAY, DESCRIPTORS[2], big_honey_drop_info::<W>)
}

/// The three kinds of the honeycomb energy, each with its actor id.
pub fn honey_kinds<W: HoneyServices>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![
        (PLACED_HONEYCOMB, placed_honeycomb_entry()),
        (HONEY_DROP, honey_drop_entry()),
        (BIG_HONEY_DROP, big_honey_drop_entry()),
    ]
}
