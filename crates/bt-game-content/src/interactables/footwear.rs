//! The shoe pickups (TU `ch/footwear.c`, overlay `chfootwear`, 12 functions): a hovering pair of
//! shoes that the player puts on by touching it when the move is learned, else a hint; the pair
//! returns after the shoes wear off.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_80800000_chfootwear` | [`first_update`] |
//! | `func_808000B8_chfootwear` | [`update`] |
//! | `func_80800364_chfootwear` | [`on_message`] |
//! | `func_80800424_chfootwear` | `set_state` (private) |
//! | `func_8080050C_chfootwear` | `can_take` (private) |
//! | `func_80800644_chfootwear` | `may_take` (private) |
//! | `func_80800664_chfootwear` | `take` (private) |
//! | `chfootwear_entrypoint_0` to `_4` | [`entry`], [`info`] of each kind |
//!
//! # Equivalence decisions
//!
//! - **\[D\] The two wrappers** `func_80800644` and `func_80800664` have no `return`: their result is
//!   the callee's, left in the result register.
//! - **\[D\] The copy** `func_800EE7F8` of the first update takes an extra argument it ignores.
//! - **\[D\] The player's position or the camera's** that kinds 2 and 3 turn towards is computed
//!   by `func_8010D600` alone; the original's preceding reads of the sensed position or the
//!   camera's (`func_8010D23C`, `func_8010D254`, `func_800E3980`) only fill the buffer it overwrites.
//! - **\[D\] The services.** One method per callee that leaves the content ([`FootwearServices`]).

use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindEntry, KindState, local, local_mut};
use crate::state::ContentWorld;
use bt_core::math::trig::normalize_degrees;
use bt_core::math::vec3::{self, Vec3, set_xz_direction_keep_y};
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::deferred::word_marker;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::kit::audio::SoundDesc;
use bt_game_core::actors::framework::markers::set_collidable;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::rotation::yaw_towards;
use bt_game_core::actors::framework::world::ActorWorld;
use bt_game_core::actors::player::{
    AbilityId, InterruptId, InterruptReply, PlayerSlot, PlayerStateTimerId, TransformationMask,
};
use bt_game_core::subsystems::effects::sparkle::SparkleKind;
use bt_game_core::subsystems::progress::GameFlag;

/// The overlay `chfootwear`'s place in the overlay table.
const OVERLAY: u16 = 620;

/// The five kinds: their actor ids and where their descriptors lie in the overlay
/// (`D_80800788_chfootwear`, `D_808007D0_chfootwear`, `D_80800818_chfootwear`,
/// `D_80800860_chfootwear`, `D_808008A8_chfootwear`). The kind's number is the row of the tables.
const KINDS: [(ActorId, u32); 5] = [
    (ActorId(0x21A), 0x8080_0788),
    (ActorId(0x22E), 0x8080_07D0),
    (ActorId(0x3DB), 0x8080_0818),
    (ActorId(0x16A), 0x8080_0860),
    (ActorId(0x471), 0x8080_08A8),
];

/// The states of a pair: hovering where the player can take it, taken (waiting for the shoes'
/// time), worn, and back (fading in again).
const HOVERING: i32 = 1;
const TAKEN: i32 = 2;
const WORN: i32 = 3;
const RETURNING: i32 = 4;

/// The flag that says the player has learned to take the shoes at all.
const SHOES_UNLOCKED: GameFlag = GameFlag(0x64F);
/// The forms that can wear the shoes (the mask 0x501).
const WEARERS: TransformationMask = TransformationMask(0x501);
/// The options of the first-time hint.
const HINT_OPTIONS: i32 = 0xE;
/// The radius of the circle the kinds 0 and 4 hover on, the speed (degrees per second) and the
/// offset of the facing from the angle.
const CIRCLE_RADIUS: f32 = 40.0;
const CIRCLE_SPEED: f32 = 70.0;
const FACING_OFFSET: f32 = 90.0;
/// The time the one-shot sound of the kind 1 plays at.
const ONE_SHOT_TIME: f32 = 0.25;
/// The turn of the kinds 2 and 3 towards the player: the factor, the dead zone and the step.
const TURN: (f32, f32, f32) = (0.1, 3.0, 120.0);
/// The alpha the pair fades to when the player can take it or an ending runs, and otherwise.
const ALPHA_NEAR: i32 = 255;
const ALPHA_FAR: i32 = 120;
/// The alpha's step per frame.
const ALPHA_STEP: i32 = 5;
/// The reply that says the player took the interrupt.
const TAKEN_REPLY: InterruptReply = InterruptReply::ACCEPTED;

/// One row of the kinds' table (`D_808006E0_chfootwear`, five halfwords per kind).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FootwearRow {
    /// The ability the player needs (halfword 0).
    pub ability: AbilityId,
    /// The interrupt that puts the shoes on (halfword 1).
    pub interrupt: InterruptId,
    /// The player's state timer that runs while the shoes are worn; 0 for none (halfword 2).
    pub timer: PlayerStateTimerId,
    /// The sparkle when the pair is taken (halfword 3).
    pub sparkle: SparkleKind,
    /// The flag of the first-time hint when the ability is not learned; `None` for 0 (halfword 4).
    pub hint: Option<GameFlag>,
}

/// The pickups' ROM content.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FootwearData {
    /// `D_808006E0_chfootwear`: the row of each kind.
    pub rows: Vec<FootwearRow>,
    /// `D_80800754_chfootwear`: the loop sound of the kinds 0 and 4.
    pub loop_sound: SoundDesc,
    /// `D_80800768_chfootwear`: the animation times that sound plays at (the list ends at -1.0).
    pub loop_times: Vec<f32>,
    /// `D_80800774_chfootwear`: the one-shot sound of the kind 1.
    pub one_shot_sound: SoundDesc,
}

/// The pair's local block (words 0 to 7).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Footwear {
    /// Words 0 to 2: where the pair hovers.
    pub home: Vec3,
    /// Word 3: the time a taken pair waits, and the pair's cooldown.
    pub cooldown: f32,
    /// Word 4: the alpha the pair fades to.
    pub target_alpha: i32,
    /// Word 5: the kind's number, the row of the tables.
    pub kind: u32,
    /// Word 6: the pair's state (not the territory bits).
    pub state: i32,
    /// Word 7: the angle on the circle.
    pub angle: f32,
}

impl KindState for Footwear {}

/// What the shoes ask of the game outside the content, one method per original callee that
/// leaves it (D-W5-41).
pub trait FootwearServices: ActorWorld + ContentWorld {
    /// `func_800DA298`: whether a progress flag is set.
    fn flag_is_set(&mut self, flag: GameFlag) -> bool;

    /// `func_800F54E4`: the main player (`PartyWorld::main_player`).
    fn main_player(&mut self) -> PlayerSlot;

    /// `func_800F6D24`: whether a control lock is on the player (`PlayerWorld::is_locked`).
    fn is_locked(&mut self, player: PlayerSlot) -> bool;

    /// `func_800F65D0`: whether the player is the main player (`PartyWorld::is_controlled`).
    fn is_controlled(&mut self, player: PlayerSlot) -> bool;

    /// `func_800C6E38`: whether an ability is learned (`ProgressWorld::ability_learned`).
    fn ability_learned(&mut self, ability: AbilityId) -> bool;

    /// `func_800F64A4`: whether the player's form is one of a mask's
    /// (`PlayerWorld::has_transformation_in`).
    fn has_transformation_in(&mut self, player: PlayerSlot, forms: TransformationMask) -> bool;

    /// `func_800F7C0C`: sends an interrupt with a value
    /// (`requests::send_interrupt_with_value`; bound `SendBounds`).
    fn send_interrupt_with_value(
        &mut self,
        player: PlayerSlot,
        interrupt: InterruptId,
        value: f32,
    ) -> InterruptReply;

    /// `_sudialog_entrypoint_0`: shows the first-time text of a flag once
    /// (`first_time::show_first_time_text`; bound `FirstTimeWorld`).
    fn show_first_time_text(&mut self, flag: GameFlag, options: i32) -> bool;

    /// `_fxsparkle_entrypoint_1`: sparkles of a kind at a position (`sparkle::spawn_sparkle`;
    /// bound `SparkleBounds`).
    fn spawn_sparkle(&mut self, position: &Vec3, kind: SparkleKind);

    /// `_subaddieDll_entrypoint_4`: sets the actor's activity radius back to its default
    /// (`false`) or to everywhere (`true`).
    fn reset_activity_radius(&mut self, actor: ActorIndex, everywhere: bool);

    /// `func_800D90A4`: steps a timer by the frame's time; whether it ran out
    /// (`FrameTime::step_timer_or_expire`).
    fn step_timer_or_expire(&mut self, timer: &mut f32) -> bool;

    /// `func_800D8FF8`: the frame's time (`FrameTime::delta`).
    fn frame_delta(&mut self) -> f32;

    /// `_subaddieaudioquick_entrypoint_4`: plays a one-shot sound once for the first time of a
    /// list that the actor's animation has passed (`audio::play_one_shot_at_any`; bound
    /// `AnimationWorld + SoundWorld`).
    fn play_one_shot_at_any(
        &mut self,
        actor: ActorIndex,
        position: Option<&Vec3>,
        sound: SoundDesc,
        times: &[f32],
    ) -> bool;

    /// `_subaddieaudioquick_entrypoint_3`: plays a one-shot sound once the actor's animation has
    /// passed a time (`audio::play_one_shot_at`; bound `AnimationWorld + SoundWorld`).
    fn play_one_shot_at(
        &mut self,
        actor: ActorIndex,
        position: Option<&Vec3>,
        sound: SoundDesc,
        time: f32,
    ) -> bool;

    /// `func_8010D600`: the main player's position while the player is present, else the
    /// camera's (`sense::player_or_camera_position`; bound `ActorWorld + PlayerWorld + ViewWorld`).
    fn player_or_camera_position(&mut self) -> Vec3;

    /// `func_80102BF8`: turns the actor's yaw towards its target yaw, damped
    /// (`rotation::turn_yaw`; bound `ActorWorld + EngineWorld`).
    fn turn_yaw(&mut self, actor: ActorIndex, factor: f32, dead_zone: f32, max_step: f32);

    /// `_glcutDll_entrypoint_20`: whether the ending cutscene runs
    /// (`director::ending_cutscene_runs`; bound `DirectorBounds`).
    fn ending_cutscene_runs(&mut self) -> bool;

    /// `func_800F549C`: the value of one of a player's state timers
    /// (`queries::state_timer_of`; bound `PlayersState`).
    fn state_timer_of(&mut self, player: PlayerSlot, timer: PlayerStateTimerId) -> f32;
}

/// The entry of the kind `number` (0 to 4) for the registry.
pub fn entry<W: FootwearServices>(number: usize) -> KindEntry<W> {
    KindEntry {
        data: kind_data(OVERLAY, KINDS[number].1),
        info: info::<W>,
    }
}

/// The kinds of this module with their actor ids.
pub fn footwear_kinds<W: FootwearServices>() -> Vec<(ActorId, KindEntry<W>)> {
    (0..KINDS.len())
        .map(|number| (KINDS[number].0, entry::<W>(number)))
        .collect()
}

/// The descriptor of a pair: the hooks of this module (the five kinds share them).
#[doc(alias = "chfootwear_entrypoint_0")]
#[doc(alias = "chfootwear_entrypoint_1")]
#[doc(alias = "chfootwear_entrypoint_2")]
#[doc(alias = "chfootwear_entrypoint_3")]
#[doc(alias = "chfootwear_entrypoint_4")]
pub fn info<W: FootwearServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W> as ActorHook<W>),
        first_update: Some(first_update::<W> as ActorHook<W>),
        on_message: Some(on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The first update: the kind's number by the actor's id (an id of none of the five keeps it),
/// the hover point is the position, the pickup yaw is the facing; the pair hovers.
#[doc(alias = "func_80800000_chfootwear")]
pub fn first_update<W: FootwearServices>(world: &mut W, actor: ActorIndex) {
    let (id, position, facing) = {
        let this = world.actors().get(actor);
        (this.ids.actor_id(), this.position, this.rotation.y)
    };
    {
        let state = local_mut::<W, Footwear>(world, actor);
        if let Some(number) = KINDS.iter().position(|&(kind_id, _)| kind_id == id) {
            state.kind = number as u32;
        }
        state.home = position;
        state.angle = 0.0;
    }
    world.actors_mut().get_mut(actor).target_pitch = facing;
    set_state(world, actor, HOVERING);
}

/// A frame: a hovering pair moves by its kind (a circle with its sound, a one-shot sound, or
/// turning towards the player) and fades towards the alpha its reachability gives; a taken pair
/// waits, a worn pair waits for the shoes' timer, a returning pair waits for the cooldown.
#[doc(alias = "func_808000B8_chfootwear")]
pub fn update<W: FootwearServices>(world: &mut W, actor: ActorIndex) {
    let (state, kind) = {
        let this = local::<W, Footwear>(world, actor);
        (this.state, this.kind)
    };
    match state {
        HOVERING => {
            match kind {
                0 | 4 => hover_on_circle(world, actor),
                1 => {
                    let position = world.actors().get(actor).position;
                    let sound = world.content().interactables.footwear.one_shot_sound;
                    world.play_one_shot_at(actor, Some(&position), sound, ONE_SHOT_TIME);
                }
                2 | 3 => face_player(world, actor),
                _ => {}
            }
            let main = world.main_player();
            let target = if may_take(world, actor, main) || world.ending_cutscene_runs() {
                ALPHA_NEAR
            } else {
                ALPHA_FAR
            };
            local_mut::<W, Footwear>(world, actor).target_alpha = target;
            let alpha = &mut world.actors_mut().get_mut(actor).alpha;
            let now = i32::from(*alpha);
            *alpha = if now < target - ALPHA_STEP {
                (now + ALPHA_STEP) as u8
            } else if target + ALPHA_STEP < now {
                (now - ALPHA_STEP) as u8
            } else {
                target as u8
            };
        }
        TAKEN => {
            if step_cooldown(world, actor) {
                let row = row_of(world, actor);
                let next = if row.timer.0 != 0 { WORN } else { RETURNING };
                set_state(world, actor, next);
            }
        }
        WORN => {
            let wearer = PlayerSlot(world.actors().get(actor).presentation.kind_index() as i32);
            let row = row_of(world, actor);
            if world.state_timer_of(wearer, row.timer) == 0.0 {
                set_state(world, actor, RETURNING);
            }
        }
        // The cooldown steps in the guard: the state stays while it runs.
        RETURNING if step_cooldown(world, actor) => set_state(world, actor, HOVERING),
        _ => {}
    }
}

/// The messages: a touch by a player's marker with the contact kind 0, with the shoes unlocked,
/// puts the shoes on the player when it can take them (the pair is taken and the player is
/// remembered) and answers 1; everything else answers 0.
#[doc(alias = "func_80800364_chfootwear")]
pub fn on_message<W: FootwearServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    if message != Message::TOUCHED {
        return 0;
    }
    let toucher = word_marker(argument as u32).expect("footwear: a touch without a toucher");
    let marker = world.markers().get(toucher);
    if marker.packed.kind() != 0 {
        return 0;
    }
    let player = marker.player();
    if world.flag_is_set(SHOES_UNLOCKED) && take(world, actor, player) {
        world
            .actors_mut()
            .get_mut(actor)
            .presentation
            .set_kind_index(player.0 as u32);
        set_state(world, actor, TAKEN);
        return 1;
    }
    0
}

/// The pair's row of the tables.
fn row_of<W: FootwearServices>(world: &W, actor: ActorIndex) -> FootwearRow {
    let kind = local::<W, Footwear>(world, actor).kind;
    world.content().interactables.footwear.rows[kind as usize]
}

/// Steps the cooldown (word 3) by the frame's time; whether it ran out.
fn step_cooldown<W: FootwearServices>(world: &mut W, actor: ActorIndex) -> bool {
    let mut cooldown = local::<W, Footwear>(world, actor).cooldown;
    let ran_out = world.step_timer_or_expire(&mut cooldown);
    local_mut::<W, Footwear>(world, actor).cooldown = cooldown;
    ran_out
}

/// The kinds 0 and 4: the loop sound, and a circle around the hover point; the facing follows
/// the angle.
fn hover_on_circle<W: FootwearServices>(world: &mut W, actor: ActorIndex) {
    let position = world.actors().get(actor).position;
    let data = &world.content().interactables.footwear;
    let (sound, times) = (data.loop_sound, data.loop_times.clone());
    world.play_one_shot_at_any(actor, Some(&position), sound, &times);
    let (home, angle) = {
        let state = local::<W, Footwear>(world, actor);
        (state.home, state.angle)
    };
    let mut offset = Vec3::ZERO;
    set_xz_direction_keep_y(&mut offset, angle, CIRCLE_RADIUS);
    offset.y = 0.0;
    let delta = world.frame_delta();
    let angle = angle + CIRCLE_SPEED * delta;
    local_mut::<W, Footwear>(world, actor).angle = angle;
    let this = world.actors_mut().get_mut(actor);
    vec3::add(&mut this.position, &home, &offset);
    this.rotation.y = normalize_degrees(angle + FACING_OFFSET);
}

/// The kinds 2 and 3: turn towards the player, or the camera when none is present.
fn face_player<W: FootwearServices>(world: &mut W, actor: ActorIndex) {
    let target = world.player_or_camera_position();
    let yaw = yaw_towards(world.actors().get(actor), &target);
    world.actors_mut().get_mut(actor).target_yaw = yaw;
    world.turn_yaw(actor, TURN.0, TURN.1, TURN.2);
}

/// Puts the pair in a state: 1 hovers (collidable, the default activity radius, visible), 2 is
/// taken (not collidable, sparkles, everywhere active, hidden, a second to wait; the state 3
/// has nothing more), 4 returns (invisible, a second to wait).
#[doc(alias = "func_80800424_chfootwear")]
fn set_state<W: FootwearServices>(world: &mut W, actor: ActorIndex, state: i32) {
    match state {
        HOVERING => {
            world.reset_activity_radius(actor, false);
            world
                .actors_mut()
                .get_mut(actor)
                .lifecycle
                .set_visible(true);
            set_collidable(world, actor, true);
        }
        TAKEN => {
            set_collidable(world, actor, false);
            let position = world.actors().get(actor).position;
            let sparkle = row_of(world, actor).sparkle;
            world.spawn_sparkle(&position, sparkle);
            world.reset_activity_radius(actor, true);
            world
                .actors_mut()
                .get_mut(actor)
                .lifecycle
                .set_visible(false);
            local_mut::<W, Footwear>(world, actor).cooldown = 1.0;
        }
        RETURNING => {
            world.actors_mut().get_mut(actor).alpha = 0;
            local_mut::<W, Footwear>(world, actor).cooldown = 1.0;
        }
        _ => {}
    }
    local_mut::<W, Footwear>(world, actor).state = state;
}

/// Whether the player can take the pair; with `commit`, the shoes are handed over (the
/// interrupt) and the first-time hint is shown when the ability is missing.
#[doc(alias = "func_8080050C_chfootwear")]
fn can_take<W: FootwearServices>(
    world: &mut W,
    actor: ActorIndex,
    player: PlayerSlot,
    commit: bool,
) -> bool {
    if !world.actors().get(actor).lifecycle.visible() {
        return false;
    }
    if world.is_locked(player) {
        return false;
    }
    if !world.is_controlled(player) {
        return false;
    }
    let row = row_of(world, actor);
    if !world.ability_learned(row.ability) {
        if commit && let Some(hint) = row.hint {
            world.show_first_time_text(hint, HINT_OPTIONS);
        }
        return false;
    }
    if !world.has_transformation_in(player, WEARERS) {
        return false;
    }
    if commit {
        let yaw = world.actors().get(actor).target_pitch;
        if world.send_interrupt_with_value(player, row.interrupt, yaw) != TAKEN_REPLY {
            return false;
        }
    }
    true
}

/// Whether the player could take the pair.
#[doc(alias = "func_80800644_chfootwear")]
fn may_take<W: FootwearServices>(world: &mut W, actor: ActorIndex, player: PlayerSlot) -> bool {
    can_take(world, actor, player, false)
}

/// Lets the player take the pair.
#[doc(alias = "func_80800664_chfootwear")]
fn take<W: FootwearServices>(world: &mut W, actor: ActorIndex, player: PlayerSlot) -> bool {
    can_take(world, actor, player, true)
}
