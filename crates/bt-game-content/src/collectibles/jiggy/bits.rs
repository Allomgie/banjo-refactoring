//! The jiggy in parts (`overlays/ch/jigsaw/bitcont.c`, overlay `chjigsawbitcont`, 11 functions): the container
//! (actor id 0x180) that holds the jiggy of a puzzle of three pieces, and the pieces (actor id 0x17F) that hop
//! out of it, wait to be touched and, when the last is collected, turn the jiggy loose.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_80800000_chjigsawbitcont` | [`set_container_state`] |
//! | `func_80800084_chjigsawbitcont` | [`container_on_message`] |
//! | `func_80800214_chjigsawbitcont` | [`container_update`] |
//! | `func_808002E4_chjigsawbitcont` | [`container_first_update`] |
//! | `func_8080040C_chjigsawbitcont` | [`piece_collected`] |
//! | `func_80800570_chjigsawbitcont` | [`set_piece_state`] |
//! | `func_80800634_chjigsawbitcont` | [`try_pick_up`] |
//! | `func_808006D8_chjigsawbitcont` | [`piece_update`] |
//! | `func_80800868_chjigsawbitcont` | [`piece_first_update`] |
//! | `func_80800890_chjigsawbitcont` | [`spawn_piece`] |
//! | `chjigsawbitcont_entrypoint_0`, `_1` | [`container_entry`], [`piece_entry`] |
//!
//! # Equivalence decisions
//!
//! - **One row** of the ROM table (`D_808009A8`) exists; the original indexes it by the placement variant, which
//!   is 0 here (the first update deletes any other).
//! - **The container's state** is two blocks: the data block 0 ([`JiggyBits`]: the places of the pieces and
//!   how many are collected) and the local block ([`JiggyBitsCue`]: the music's cue).
//! - **The piece's local block** is the kit's [`Hop`] (words 0 to 7), as the bounce functions read it.
//! - **\[D\]** The container's first update and update, and the collected function, are declared `int` and
//!   return nothing.

use bt_core::math::vec3::{ShortVec3, Vec3, copy, short_to_float};
use bt_game_core::actors::framework::KindEntry;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::draw::draw_nothing;
use bt_game_core::actors::framework::kind::{ActorId, ActorInfo};
use bt_game_core::actors::framework::kit::bounce::{Bouncer, Hop, step_bounce};
use bt_game_core::actors::framework::kit::util::reset_activity_radius;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::spawn::spawn_at_actor;
use bt_game_core::collectibles::{CollectibleCategory, CollectibleRef};
use bt_game_core::subsystems::progress::GameFlag;

use super::shared::{JiggyServices, follow_path_hook, standard_draw_hook};
use crate::collectibles::pickups::shared::kind_entry;
use crate::kind::{KindState, block_mut, local_mut};

/// The actor id of the container.
pub const JIGGY_BITS_CONTAINER: ActorId = ActorId(0x180);

/// The actor id of a piece.
pub const JIGGY_BITS_PIECE: ActorId = ActorId(0x17F);

/// The overlay `chjigsawbitcont`'s place in the overlay table.
const OVERLAY: u16 = 418;

/// Where the descriptors lie (`D_808009B8_chjigsawbitcont`, `D_80800A28_chjigsawbitcont`).
const CONTAINER_DESCRIPTOR: u32 = 0x8080_09B8;
const PIECE_DESCRIPTOR: u32 = 0x8080_0A28;

/// The marker id the places of the pieces carry, and how many there are.
const PLACE_MARKER_ID: i32 = 0x312;
const PLACES: usize = 3;

/// The placement variant of the one container, which the first update subtracts.
const VARIANT_BASE: u32 = 50;

/// The music track of the pieces' tune, and how it fades out (volume and milliseconds).
const TUNE_TRACK: i32 = 5;
const TUNE_FADE_MS: i32 = 8000;
const TUNE_FULL: i32 = 0x7FFF;

/// How long the tune plays on for the whole puzzle, in seconds.
const CUE_SECONDS: f32 = 1.75;

/// The kind states of the container and of a piece.
/// The message that asks the container to show its pieces (the original's 0xA; the argument is the variant).
const SHOW_PIECES: Message = Message(0xA);
const CONTAINER_ASKED: u32 = 2;
const PIECE_WAITING: u32 = 1;
const PIECE_BOUNCING: u32 = 2;
const PIECE_AT_REST: u32 = 3;
const PIECE_PLACED: u32 = 4;

/// The container's message after the actor loop with this argument means the last piece is collected.
const LAST_PIECE: u32 = u32::MAX;

/// The bounces a piece hops before it rests, and after its first landing.
const BOUNCES: u32 = 3;
const BOUNCES_AFTER_LANDING: u32 = 2;

/// The range of a piece's launch speed.
const LAUNCH_SPEED_MAX: f32 = 250.0;

/// What a piece's first update sets.
const PIECE_SCALE: f32 = 0.2;
const PIECE_GRAVITY: f32 = -1500.0;
const PIECE_START_LAUNCH: f32 = 840.0;

/// A piece spins this many degrees a second while it bounces high.
const SPIN_PER_SECOND: f32 = 360.0;

/// How far a piece can be seen from and be touched at.
const SIGHT_RADIUS: f32 = 50.0;
const TOUCH_RADIUS: i32 = 0x32;

/// The chance of a sparkle of a resting piece, per frame it is in view and the frame counter allows.
const SPARKLE_CHANCE: f32 = 0.1;

/// One row of the table of the puzzles in parts (`D_808009A8_chjigsawbitcont`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct JiggyBitsRow {
    /// The number of the jiggy the puzzle gives.
    pub jiggy: u32,
    /// How many pieces the puzzle has.
    pub pieces: i16,
    /// The least and the most seconds a piece waits before it hops out.
    pub delay: (f32, f32),
    /// The flag that says the container has shown its pieces.
    pub seen: GameFlag,
    /// The flag of the first piece; the others follow.
    pub first_piece_flag: GameFlag,
}

/// The container's data block 0.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct JiggyBits {
    /// Where the pieces come to rest (`_gccubesearch_entrypoint_9` finds the places).
    pub points: [Vec3; PLACES],
    /// How many pieces are collected.
    pub collected: i16,
}

impl KindState for JiggyBits {}

/// The container's local block: the cue of the tune.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct JiggyBitsCue {
    /// Seconds the tune plays on for.
    pub cue: f32,
}

impl KindState for JiggyBitsCue {}

/// A piece's local block.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct JiggyPiece {
    /// The hop: the home, the launch speed, the velocity and the gravity.
    pub hop: Hop,
}

impl KindState for JiggyPiece {}

/// The one row of the table.
///
/// # Panics
///
/// If the content holds no row (the ROM's does).
fn row_of<W: JiggyServices>(world: &W) -> JiggyBitsRow {
    world.content().collectibles.jiggy.bits_rows[0]
}

/// `func_80800000_chjigsawbitcont`: sets the container's animation; in state 2 the first time makes the
/// container tell itself ([`defer_message`](JiggyServices::defer_message)) that the pieces were shown.
#[doc(alias = "func_80800000_chjigsawbitcont")]
pub fn set_container_state<W: JiggyServices>(world: &mut W, actor: ActorIndex, state: u32) {
    world.start_state(actor, AnimationIndex(state));
    let row = row_of(world);
    if state == CONTAINER_ASKED && !world.flag_is_set(row.seen) {
        world.set_progress_flag(row.seen);
        world.defer_message(actor, 0);
    }
}

/// `func_80800084_chjigsawbitcont`: the container's message hook: after the actor loop the pieces hop out (or,
/// with the last piece collected, the jiggy); `ACTIVATED` runs the first update early and asks for state 2.
#[doc(alias = "func_80800084_chjigsawbitcont")]
pub fn container_on_message<W: JiggyServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    let row = row_of(world);
    match message {
        Message::AFTER_LOOP => {
            if argument == -1 {
                let item = CollectibleRef::new(row.jiggy, CollectibleCategory::JIGGIES);
                super::collect::start(world, actor, item, false);
            } else {
                let mut collected = 0;
                for piece in 0..row.pieces {
                    if !world.flag_is_set(GameFlag(row.first_piece_flag.0 + piece as u16)) {
                        spawn_piece(world, actor, piece as usize, argument);
                    } else {
                        collected += 1;
                    }
                }
                {
                    let state = block_mut::<W, JiggyBits>(world, actor, 0);
                    state.collected = state.collected.wrapping_add(collected);
                }
            }
            1
        }
        SHOW_PIECES => {
            if !world.actors().get(actor).behaviour.first_update_done() {
                world.run_first_update(actor);
            }
            let variant = world.actors().get(actor).behaviour.placement_value();
            if argument as u32 == variant && !world.flag_is_set(row.seen) {
                set_container_state(world, actor, CONTAINER_ASKED);
            }
            1
        }
        _ => 0,
    }
}

/// `func_80800214_chjigsawbitcont`: the container's update: the tune's cue runs down; when it is out and
/// pieces are missing, the tune fades out.
#[doc(alias = "func_80800214_chjigsawbitcont")]
pub fn container_update<W: JiggyServices>(world: &mut W, actor: ActorIndex) {
    if !world.actors().get(actor).lifecycle.kind_latch() {
        return;
    }
    let delta = world.frame_delta();
    let cue = {
        let state = local_mut::<W, JiggyBitsCue>(world, actor);
        state.cue -= delta;
        state.cue
    };
    if cue < 0.0 {
        local_mut::<W, JiggyBitsCue>(world, actor).cue = 0.0;
        world
            .actors_mut()
            .get_mut(actor)
            .lifecycle
            .set_kind_latch(false);
        let row = row_of(world);
        let collected = block_mut::<W, JiggyBits>(world, actor, 0).collected;
        if collected < row.pieces && world.track_playing(TUNE_TRACK) {
            world.fade_track(TUNE_TRACK, 0, TUNE_FADE_MS);
            world.stop_track_when_silent(TUNE_TRACK);
        }
    }
}

/// `func_808002E4_chjigsawbitcont`: the container's first update: only the variant 50 stays; a collected jiggy
/// deletes the container; the places of the pieces are looked up; a puzzle already seen shows its pieces.
#[doc(alias = "func_808002E4_chjigsawbitcont")]
pub fn container_first_update<W: JiggyServices>(world: &mut W, actor: ActorIndex) {
    let row = row_of(world);
    let variant = world
        .actors()
        .get(actor)
        .behaviour
        .placement_value()
        .wrapping_sub(VARIANT_BASE);
    world
        .actors_mut()
        .get_mut(actor)
        .behaviour
        .set_placement_value(variant);
    if world.actors().get(actor).behaviour.placement_value() != 0 {
        world.mark_for_deletion(actor);
        return;
    }
    let item = CollectibleRef::new(row.jiggy, CollectibleCategory::JIGGIES);
    if world.collected_state(item) != 0 {
        world.mark_for_deletion(actor);
        return;
    }
    let found = world.props_with_id(PLACE_MARKER_ID, PLACES);
    let places: Vec<ShortVec3> = found
        .iter()
        .map(|prop| world.framework().props.node(*prop).position)
        .collect();
    let state = block_mut::<W, JiggyBits>(world, actor, 0);
    state.collected = 0;
    for (point, place) in state.points.iter_mut().zip(&places) {
        short_to_float(point, place);
    }
    if world.flag_is_set(row.seen) {
        // The pieces of a puzzle already seen are placed at once.
        world.defer_message(actor, 1);
    }
}

/// `func_8080040C_chjigsawbitcont`: a piece is collected: the container counts it and sets its flag; the last
/// one collects the jiggy and tells the container so, the others cue the tune.
///
/// # Panics
///
/// If the piece has no partner (the container's marker).
#[doc(alias = "func_8080040C_chjigsawbitcont")]
pub fn piece_collected<W: JiggyServices>(world: &mut W, piece: ActorIndex) {
    let row = row_of(world);
    let (partner, number) = {
        let this = world.actors().get(piece);
        (
            this.partner.expect("a piece has its container"),
            this.ids.kind_value(),
        )
    };
    let container = world.actor_of_marker(partner);
    let (collected, pieces) = {
        let state = block_mut::<W, JiggyBits>(world, container, 0);
        state.collected = state.collected.wrapping_add(1);
        (state.collected, row.pieces)
    };
    world.set_progress_flag(GameFlag(row.first_piece_flag.0 + number as u16));
    if collected == pieces {
        world.mark_collected(CollectibleRef::new(row.jiggy, CollectibleCategory::JIGGIES));
        world.start_track(TUNE_TRACK);
        world.defer_message(container, LAST_PIECE);
        return;
    }
    if !world.actors().get(container).lifecycle.kind_latch() {
        local_mut::<W, JiggyBitsCue>(world, container).cue =
            CUE_SECONDS * (f32::from(collected) / f32::from(pieces));
        world.start_track(TUNE_TRACK);
    } else {
        local_mut::<W, JiggyBitsCue>(world, container).cue +=
            CUE_SECONDS * (1.0 / f32::from(pieces));
        world.fade_track(TUNE_TRACK, TUNE_FULL, TUNE_FADE_MS);
    }
    world
        .actors_mut()
        .get_mut(container)
        .lifecycle
        .set_kind_latch(true);
}

/// `func_80800570_chjigsawbitcont`: sets a piece's animation and what its state needs: 2 starts the hops, 3 and
/// 4 put it at its home.
#[doc(alias = "func_80800570_chjigsawbitcont")]
pub fn set_piece_state<W: JiggyServices>(world: &mut W, actor: ActorIndex, state: u32) {
    world.start_state(actor, AnimationIndex(state));
    match world.actors().get(actor).territory.kind_state() {
        PIECE_BOUNCING => {
            let launch = world.next_float_in(0.0, LAUNCH_SPEED_MAX);
            let position = world.actors().get(actor).position;
            world
                .actors_mut()
                .get_mut(actor)
                .presentation
                .set_kind_index(BOUNCES);
            let hop = &mut local_mut::<W, JiggyPiece>(world, actor).hop;
            hop.launch_speed = launch;
            hop.plan(&position);
            world
                .actors_mut()
                .get_mut(actor)
                .lifecycle
                .set_visible(true);
        }
        PIECE_AT_REST => {
            go_home(world, actor);
            reset_activity_radius(world, actor, false);
        }
        PIECE_PLACED => {
            go_home(world, actor);
            world
                .actors_mut()
                .get_mut(actor)
                .lifecycle
                .set_visible(true);
        }
        _ => {}
    }
}

/// The piece's position becomes its home (the hop's target).
fn go_home<W: JiggyServices>(world: &mut W, actor: ActorIndex) {
    let home = local_mut::<W, JiggyPiece>(world, actor).hop.target;
    copy(&mut world.actors_mut().get_mut(actor).position, &home);
}

/// `func_80800634_chjigsawbitcont`: a piece in view sparkles now and then; one the player is near is
/// collected and deleted.
#[doc(alias = "func_80800634_chjigsawbitcont")]
pub fn try_pick_up<W: JiggyServices>(world: &mut W, actor: ActorIndex) {
    let position = world.actors().get(actor).position;
    if world.sphere_is_visible(&position, SIGHT_RADIUS)
        && world.frame_count() & 3 == 0
        && world.next_unit() < SPARKLE_CHANCE
    {
        let script = world.content().collectibles.jiggy.piece_sparkle;
        world.create_from_script(&position, None, 1.0, 2, script);
    }
    if world
        .framework()
        .player_sense
        .noticeable_player_within(&position, TOUCH_RADIUS)
    {
        piece_collected(world, actor);
        world.mark_for_deletion(actor);
    }
}

/// `func_808006D8_chjigsawbitcont`: a piece's update: state 1 waits for its delay; state 2 hops, high at first
/// and spinning, then lower until it rests; 3 and 4 wait to be picked up.
#[doc(alias = "func_808006D8_chjigsawbitcont")]
pub fn piece_update<W: JiggyServices>(world: &mut W, actor: ActorIndex) {
    match world.actors().get(actor).territory.kind_state() {
        PIECE_WAITING => {
            world
                .actors_mut()
                .get_mut(actor)
                .lifecycle
                .set_visible(false);
            if world.actors().get(actor).timer > 0.0 {
                let delta = world.frame_delta();
                world.actors_mut().get_mut(actor).timer -= delta;
            } else {
                set_piece_state(world, actor, PIECE_BOUNCING);
            }
        }
        PIECE_BOUNCING => {
            let delta = world.frame_delta();
            try_pick_up(world, actor);
            let sound = world.content().collectibles.jiggy.piece_sound;
            let count = world.actors().get(actor).presentation.kind_index();
            if count >= BOUNCES {
                if bounce_on_floor(world, actor) {
                    world
                        .actors_mut()
                        .get_mut(actor)
                        .presentation
                        .set_kind_index(BOUNCES_AFTER_LANDING);
                    let position = world.actors().get(actor).position;
                    world.play_one_shot(actor, &position, sound);
                }
                let spin = SPIN_PER_SECOND * delta;
                let this = world.actors_mut().get_mut(actor);
                this.rotation.y += spin;
                this.rotation.x += spin;
            } else if hop_height(world, actor) {
                let left = count.wrapping_sub(1);
                world
                    .actors_mut()
                    .get_mut(actor)
                    .presentation
                    .set_kind_index(left);
                if left == 0 || left > BOUNCES {
                    set_piece_state(world, actor, PIECE_AT_REST);
                }
                let position = world.actors().get(actor).position;
                world.play_one_shot(actor, &position, sound);
            }
        }
        PIECE_AT_REST | PIECE_PLACED => try_pick_up(world, actor),
        _ => {}
    }
}

/// `_subaddiebounce_entrypoint_1` on the piece's hop: the bounce on the floor of its home.
fn bounce_on_floor<W: JiggyServices>(world: &mut W, actor: ActorIndex) -> bool {
    let mut position = world.actors().get(actor).position;
    let mut hop = local_mut::<W, JiggyPiece>(world, actor).hop;
    let landed = step_bounce(
        Bouncer {
            position: &mut position,
            velocity: &mut hop.velocity,
            floor: hop.target.y,
            gravity: hop.gravity,
        },
        world.frame_time(),
    );
    local_mut::<W, JiggyPiece>(world, actor).hop = hop;
    world.actors_mut().get_mut(actor).position = position;
    landed
}

/// `_subaddiebounce_entrypoint_2` on the piece's hop: one step of the hop in its height.
fn hop_height<W: JiggyServices>(world: &mut W, actor: ActorIndex) -> bool {
    let mut position = world.actors().get(actor).position;
    let mut hop = local_mut::<W, JiggyPiece>(world, actor).hop;
    let landed = hop.step_height(&mut position, world.frame_time());
    local_mut::<W, JiggyPiece>(world, actor).hop = hop;
    world.actors_mut().get_mut(actor).position = position;
    landed
}

/// `func_80800868_chjigsawbitcont`: a piece's first update: its size, gravity and launch speed.
#[doc(alias = "func_80800868_chjigsawbitcont")]
pub fn piece_first_update<W: JiggyServices>(world: &mut W, actor: ActorIndex) {
    world.actors_mut().get_mut(actor).scale = PIECE_SCALE;
    let hop = &mut local_mut::<W, JiggyPiece>(world, actor).hop;
    hop.gravity = PIECE_GRAVITY;
    hop.launch_speed = PIECE_START_LAUNCH;
}

/// `func_80800890_chjigsawbitcont`: spawns a piece for a place: its home is the place, its delay is drawn from
/// the row; mode 0 lets it wait, mode 1 puts it at once at rest.
///
/// # Panics
///
/// If the spawn makes no actor (the original writes through the result).
#[doc(alias = "func_80800890_chjigsawbitcont")]
pub fn spawn_piece<W: JiggyServices>(
    world: &mut W,
    container: ActorIndex,
    index: usize,
    mode: i32,
) {
    let row = row_of(world);
    let piece = spawn_at_actor(world, JIGGY_BITS_PIECE, container).expect("a piece is spawned");
    let place = block_mut::<W, JiggyBits>(world, container, 0).points[index];
    let marker = world.actors().get(container).marker;
    let delay = world.next_float_in(row.delay.0, row.delay.1);
    {
        let this = world.actors_mut().get_mut(piece);
        this.ids.set_kind_value(index as u32);
        this.partner = marker;
        this.timer = delay;
    }
    local_mut::<W, JiggyPiece>(world, piece).hop.target = place;
    match mode {
        0 => reset_activity_radius(world, piece, true),
        1 => set_piece_state(world, piece, PIECE_PLACED),
        _ => {}
    }
}

/// The container's descriptor entry.
pub fn container_info<W: JiggyServices>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: JIGGY_BITS_CONTAINER,
        first_update: Some(container_first_update::<W>),
        update: Some(container_update::<W>),
        alternative_update: Some(follow_path_hook::<W>),
        draw: Some(draw_nothing::<W>),
        on_message: Some(container_on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The piece's descriptor entry.
pub fn piece_info<W: JiggyServices>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: JIGGY_BITS_PIECE,
        first_update: Some(piece_first_update::<W>),
        update: Some(piece_update::<W>),
        alternative_update: Some(follow_path_hook::<W>),
        draw: Some(standard_draw_hook::<W>),
        ..ActorInfo::default()
    }
}

/// `chjigsawbitcont_entrypoint_0`: the container's entry of the family's list.
#[doc(alias = "chjigsawbitcont_entrypoint_0")]
pub fn container_entry<W: JiggyServices>() -> KindEntry<W> {
    kind_entry(OVERLAY, CONTAINER_DESCRIPTOR, container_info::<W>)
}

/// `chjigsawbitcont_entrypoint_1`: the piece's entry of the family's list.
#[doc(alias = "chjigsawbitcont_entrypoint_1")]
pub fn piece_entry<W: JiggyServices>() -> KindEntry<W> {
    kind_entry(OVERLAY, PIECE_DESCRIPTOR, piece_info::<W>)
}
