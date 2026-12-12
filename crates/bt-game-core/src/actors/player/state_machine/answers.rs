//! The default answers to an interrupt (`core2/1E72EA0.c`): the entry of the three hooks most
//! states name, the hit's origin and the five small helpers the arms share.
//!
//! Wave 4c's rest of `g3/answers` ports the nine originals the plan `4c/g3/answers.md` names:
//!
//! * [`answer_interrupt`] (`func_80099B94`): the switch over the interrupt's code. The original
//!   is one function of 92 `case`s; here the entry reads the code, asks the thirteen families of
//!   the files below in turn (each a `match` over its own codes, `None` for a code that is not
//!   its) and ends as the original does: the reply, then the state.
//! * [`answer_interrupt_carrying`] (`func_8009AB78`) and [`answer_interrupt_later`]
//!   (`func_80099AA8`): the hooks of the states that can carry a thing and of the states that
//!   take nothing now.
//! * [`set_hit_origin`] (`func_800995B8`) and the helpers `drop_to_last_health`
//!   (`func_800996E0`), `squashed_state` (`func_80099730`), `hit_from_ahead` (`func_800997BC`),
//!   `hurt_or_death_state` (`func_80099840`) and `mount_state` (`func_80099B54`).
//!
//! What the families need of the rest of the game goes through the service traits of the other
//! modules; everything else it needs is the narrow trait [`AnswerWorld`] (listed in the
//! report).
//!
//! Equivalence decisions:
//!
//! * The original's three jumps into another arm (`BITTEN_UNLESS_SHRUGGED` into `BITTEN`, `HIT`
//!   into `HIT_UNGUARDED`, `HIT_FROM_MARKER` into `HIT_FROM_MARKER_UNGUARDED`) and its one
//!   fall-through (`KILLED_FROM_AHEAD` into `HIT_FROM_AHEAD`) are a guard or a step followed by
//!   the other arm's body, which both arms call.
//! * `result` and `state` of the original are the two fields of [`Answer`]; they are independent
//!   (the squash arms leave the reply `IGNORED` with a state, `REJOINED` neither).
//! * The byte the original's `func_800995B8` writes first (+0x2B of the common block, set to 1)
//!   is [`CommonState::set_hit_kind`](crate::actors::player::CommonState::set_hit_kind).
//! * Where the original reads a marker through a null pointer (an interrupt sent without the
//!   marker its arm needs) the port panics with a message of its own (glitch candidates).

pub mod drone;
pub mod hits;
pub mod items;
pub mod movement;
pub mod pair;
pub mod view;

use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::world::EngineWorld;
use crate::actors::player::party::duo::SplitOff;
use crate::actors::player::state_machine::drone::DroneBounds;
use crate::actors::player::state_machine::form_data::{death_state, hurt_state, riding_state};
use crate::actors::player::state_machine::set_state;
use crate::actors::player::{
    DuoState, EggKind, InterruptArgs, InterruptId, InterruptReply, PartyMode, PlayerFlagId,
    PlayerSlot, PlayerStateId, PlayerStateTimerId, PlayersState, TransformationId,
    TransformationMask,
};
use crate::world::transit::ReturnPoint;
use bt_core::math::vec3::{Vec3, set_xz_direction, set_xz_direction_keep_y};

// The codes of the interrupt (answers plan §8; (P) there: provisional names).
impl InterruptId {
    pub const PAIR_PAD_LEFT_AGAIN: Self = Self(0x05);
    pub const CLIMB: Self = Self(0x0C);
    pub const HIT_FROM_AHEAD: Self = Self(0x0B);
    pub const TIME_UP: Self = Self(0x0F);
    pub const DROWN: Self = Self(0x11);
    pub const DROP_CARRIED: Self = Self(0x12);
    pub const KILLED_FROM_AHEAD: Self = Self(0x13);
    pub const JUMP: Self = Self(0x14);
    pub const HALT: Self = Self(0x15);
    pub const USE_CARRIED: Self = Self(0x16);
    pub const CUTSCENE_WORD: Self = Self(0x17);
    pub const FALL: Self = Self(0x19);
    pub const WEAR_SHOES_A: Self = Self(0x1A);
    pub const WEAR_WADING_BOOTS: Self = Self(0x1B);
    pub const CONTROL_LISTENING: Self = Self(0x1C);
    pub const CONTROL_WAITING: Self = Self(0x1D);
    pub const CONTROL_LOCKED: Self = Self(0x1E);
    pub const HIT: Self = Self(0x1F);
    pub const HIT_FROM_POINT: Self = Self(0x20);
    pub const HIT_FROM_MARKER: Self = Self(0x21);
    pub const PUSHED_FROM_POINT: Self = Self(0x23);
    pub const PUSHED_FROM_MARKER: Self = Self(0x24);
    pub const CONTROL_FACING: Self = Self(0x25);
    pub const KILLED: Self = Self(0x26);
    pub const MOUNT: Self = Self(0x27);
    pub const WEAR_SHOES_B: Self = Self(0x29);
    pub const TIME_UP_AGAIN: Self = Self(0x2A);
    pub const WEAR_SHOES_C: Self = Self(0x2B);
    pub const THROWN: Self = Self(0x2D);
    pub const HIT_FROM_POINT_UNGUARDED: Self = Self(0x2E);
    pub const DRAGGED: Self = Self(0x2F);
    pub const TIME_UP_KILLED: Self = Self(0x30);
    pub const HIT_UNGUARDED: Self = Self(0x31);
    pub const CODE_32: Self = Self(0x32);
    pub const HIT_FROM_MARKER_UNGUARDED: Self = Self(0x33);
    pub const SUCKED_UNDER: Self = Self(0x34);
    pub const JIGGY_COLLECTED: Self = Self(0x35);
    pub const VANISH: Self = Self(0x37);
    pub const STONY_KICKED: Self = Self(0x38);
    pub const LOOK: Self = Self(0x39);
    pub const PAIR_PAD_ENTERED: Self = Self(0x3A);
    pub const PAIR_PAD_ENTERED_APART: Self = Self(0x3B);
    pub const SPLIT_OFF_MUMBO: Self = Self(0x3C);
    pub const REJOIN_AFTER_MUMBO: Self = Self(0x3D);
    pub const SPLIT_OFF_PARTNER: Self = Self(0x3E);
    pub const SPLIT_OFF_GOLDEN_GOLIATH: Self = Self(0x3F);
    pub const REJOIN_OFFERED: Self = Self(0x40);
    pub const REJOIN_WITHDRAWN: Self = Self(0x41);
    pub const CRASH_OUT: Self = Self(0x44);
    pub const CHOKE: Self = Self(0x45);
    pub const HIT_BY_EGG: Self = Self(0x47);
    pub const CODE_48: Self = Self(0x48);
    pub const PLAIN_JUMP_NEXT: Self = Self(0x49);
    pub const JUMP_KIND_ONE: Self = Self(0x4A);
    pub const SPLIT_OFF_CLOCKWORK: Self = Self(0x4C);
    pub const CLOCKWORK_RELEASED: Self = Self(0x4D);
    pub const SHOT: Self = Self(0x4E);
    pub const BITTEN_UNLESS_SHRUGGED: Self = Self(0x51);
    pub const SWALLOWED: Self = Self(0x52);
    pub const COUGH_ON: Self = Self(0x56);
    pub const COUGH_OFF: Self = Self(0x57);
    pub const SQUASHED: Self = Self(0x59);
    pub const SQUASHED_TO_LAST_HEALTH: Self = Self(0x5A);
    pub const SQUASHED_SIDEWAYS: Self = Self(0x5B);
    pub const SQUASHED_SIDEWAYS_TO_LAST_HEALTH: Self = Self(0x5C);
    pub const CODE_5D: Self = Self(0x5D);
    pub const LOOK_FIXED: Self = Self(0x5E);
    pub const UNLIMITED_EGGS: Self = Self(0x5F);
    pub const REJOINED: Self = Self(0x60);
    pub const FIRST_PERSON_EVENT: Self = Self(0x61);
    pub const CODE_62: Self = Self(0x62);
    pub const CODE_63: Self = Self(0x63);
    pub const WALK_TO_ACTOR: Self = Self(0x66);
    pub const TURN_INVISIBLE: Self = Self(0x67);
    pub const FIRED: Self = Self(0x68);
    pub const CODE_69: Self = Self(0x69);
    pub const BITTEN: Self = Self(0x6A);
    pub const FIRST_PERSON_FORBIDDEN: Self = Self(0x6B);
    pub const FIRST_PERSON_ALLOWED: Self = Self(0x6C);
    pub const BUBBLED: Self = Self(0x6F);
    pub const BUBBLED_AGAIN: Self = Self(0x7C);
    pub const GIVE_ITEM: Self = Self(0x7D);
    pub const CODE_81: Self = Self(0x81);
    pub const KNOCKBACK_ATTACKER: Self = Self(0x89);
    pub const SELECT_EGG: Self = Self(0x8A);
    pub const SILO_WAIT: Self = Self(0x8B);
    pub const RESET_FALL_HEIGHT: Self = Self(0x8C);
    pub const FALL_TO_DEATH: Self = Self(0x91);
    pub const DRAGGED_HURT: Self = Self(0x92);
    pub const CODE_93: Self = Self(0x93);
    pub const SET_RETURN_POINT: Self = Self(0x95);
    pub const DROP_RETURN_POINT: Self = Self(0x96);
    /// 0x70: the bubble pops (named by the drone's bubbled mode).
    pub const BUBBLE_POPPED: Self = Self(0x70);
    /// 0x7B: the player struggles in the bubble (named by the drone's bubbled mode).
    pub const BUBBLE_STRUGGLE: Self = Self(0x7B);
    /// 0x8F: the walk the drone asked for is over (named by the drone's goto mode).
    pub const END_WALK: Self = Self(0x8F);
    pub const RETURN_TO_MAP: Self = Self(0x97);
    pub const THROWN_HARD: Self = Self(0x98);
    pub const SQUASH_ONLY: Self = Self(0x9A);
}

/// The flags the answers set that main's `PlayerFlagId` has no name for (the numbers are the
/// original's `BaFlagId`; the names are the plan's, provisional).
pub(super) mod flag {
    use crate::actors::player::PlayerFlagId;

    pub const TIME_UP_PENDING: PlayerFlagId = PlayerFlagId(0x06);
    pub const JIGGY_DANCE_PENDING: PlayerFlagId = PlayerFlagId(0x1A);
    pub const LOOK_24: PlayerFlagId = PlayerFlagId(0x24);
    pub const LOOK_25: PlayerFlagId = PlayerFlagId(0x25);
    pub const LOOK_2E: PlayerFlagId = PlayerFlagId(0x2E);
    pub const LOOK_2F: PlayerFlagId = PlayerFlagId(0x2F);
    pub const LOOK_30: PlayerFlagId = PlayerFlagId(0x30);
    pub const LOOK_3A: PlayerFlagId = PlayerFlagId(0x3A);
    pub const SHOES_B_PENDING: PlayerFlagId = PlayerFlagId(0x37);
    pub const SHOES_C_PENDING: PlayerFlagId = PlayerFlagId(0x38);
}

/// Where a hit came from (`func_800995B8`'s modes 0 to 3; 1 and 3 are the same computation).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HitOrigin {
    /// The interrupt's marker (mode 0): the position of its prop.
    Marker,
    /// The interrupt's position (modes 1 and 3).
    Position,
    /// A point ahead of the main player (mode 2); the hit kind is taken from the interrupt's
    /// second word.
    AheadOfMainPlayer,
}

/// What an arm leaves for the common end of [`answer_interrupt`]: the original's two locals
/// `result` and `state`, which are independent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Answer {
    pub reply: InterruptReply,
    pub next: PlayerStateId,
}

impl Answer {
    /// The reply `IGNORED` and no state.
    pub const IGNORED: Answer = Answer {
        reply: InterruptReply::IGNORED,
        next: PlayerStateId::NONE,
    };
    /// The reply `ACCEPTED` and no state.
    pub const ACCEPTED: Answer = Answer {
        reply: InterruptReply::ACCEPTED,
        next: PlayerStateId::NONE,
    };

    /// The reply `ACCEPTED` and a state.
    pub fn accepted(next: PlayerStateId) -> Answer {
        Answer {
            reply: InterruptReply::ACCEPTED,
            next,
        }
    }

    /// The reply `IGNORED` and a state (the squash arms).
    pub fn ignored_with(next: PlayerStateId) -> Answer {
        Answer {
            reply: InterruptReply::IGNORED,
            next,
        }
    }
}

/// What the default answers ask of the rest of the game: one method for each original outside this
/// module that the answers call, with the arguments the original gets. The wide service traits of
/// the other modules (`PlayerWorld`, `PartyWorld`, `AbilitiesWorld`, ...) have most of them; a
/// bundle of those would make every world that runs the answers implement the whole of them, so the
/// answers take the narrow trait, and the world forwards each method to the module that owns it
/// (as `CollisionBounds` does for the collision's update).
pub trait AnswerWorld {
    /// `func_800A17A8`: changes the player's health by `delta` (negative: damage).
    fn change_health(&mut self, player: PlayerSlot, delta: i32);
    /// `func_800A1718`: the player's health.
    fn health(&mut self, player: PlayerSlot) -> i32;
    /// `func_800956B8`: forgets the height the player started to fall from.
    fn reset_fall_height(&mut self, player: PlayerSlot);
    /// `func_8008FE68`: where the main player is.
    fn main_player_position(&mut self) -> Vec3;
    /// `func_80090010`: the main player's yaw.
    fn main_player_yaw(&mut self) -> f32;
    /// `func_8008FD48`: the main player's transformation.
    fn main_player_transformation(&mut self) -> TransformationId;
    /// `func_8008E974`: whether the player's marker is collidable.
    fn marker_collidable(&mut self, player: PlayerSlot) -> bool;
    /// `_basquash_entrypoint_3`: squashes the player (1: flat, 2: sideways).
    fn squash(&mut self, player: PlayerSlot, kind: i32);
    /// `_bainvisible_entrypoint_5`: makes the player invisible for a time.
    fn make_invisible(&mut self, player: PlayerSlot, time: f32);
    /// `func_8008F6B8`: the player takes the item into its hands.
    fn hold_item(&mut self, player: PlayerSlot, item: i32);
    /// `_bahold_entrypoint_4`: the player lets go of what it holds.
    fn release_held(&mut self, player: PlayerSlot);
    /// `_bafpctrl_entrypoint_13`: allows or forbids the first person.
    fn allow_first_person(&mut self, player: PlayerSlot, allowed: i32);
    /// `_bafpctrl_entrypoint_19`: turns the first person off when it is active and lets go of the
    /// camera's view.
    fn first_person_off_if_active(&mut self, player: PlayerSlot);
    /// `_bsfirstp_entrypoint_26`: the first person's own answer to `FIRST_PERSON_EVENT`.
    fn answer_first_person_interrupt(&mut self, player: PlayerSlot);
    /// `func_800A9420`: whether the player's view is bound to a camera.
    fn view_is_bound(&mut self, player: PlayerSlot) -> bool;
    /// `func_8008ED88`: makes the player walk to an actor as a drone.
    fn walk_to_actor(&mut self, player: PlayerSlot, point: &Vec3, actor: MarkerId);
    /// `_suegg_entrypoint_6`: the kind of the egg a marker belongs to (its other result, the
    /// position before the last step, is not used).
    fn egg_kind_of(&mut self, egg: MarkerId) -> EggKind;
    /// `_gcegg_entrypoint_7`: the number an egg kind hits with.
    fn egg_hit_kind(&mut self, egg: EggKind) -> u8;
    /// `func_80094430`: starts (a time) or ends (0) the unlimited eggs.
    fn set_unlimited_eggs(&mut self, player: PlayerSlot, time: f32);
    /// `func_80094574`: selects the egg kind named by the low byte of `word`.
    fn select_egg(&mut self, player: PlayerSlot, word: i32);
    /// `_badeathmatch_entrypoint_5`: changes the deathmatch ammunition of an egg kind.
    fn change_ammo(&mut self, player: PlayerSlot, egg: EggKind, delta: i32);
    /// `func_800D175C`: adds to a counter of the collectibles.
    fn add_to_counter(&mut self, counter: i32, amount: i32);
    /// `func_8009EC08`: the return point, if there is one.
    fn return_point(&mut self) -> Option<ReturnPoint>;
    /// `func_8009EB24`: pushes a return point.
    fn push_return_point(&mut self, point: ReturnPoint);
    /// `func_8009EBD0`: drops the return point.
    fn pop_return_point(&mut self);
    /// `func_800A05DC`: returns the player to the map of the return point.
    fn return_to_map(&mut self, player: PlayerSlot);
    /// `func_8008DAA8`: whether the player is the one the buttons control.
    fn is_controlled(&mut self, player: PlayerSlot) -> bool;
    /// `func_8008E23C`: whether the pair is split up.
    fn is_split_up(&mut self) -> bool;
    /// `_baduo_entrypoint_7`: sets the pair's state.
    fn set_duo_state(&mut self, player: PlayerSlot, state: DuoState);
    /// `func_800F911C`: sets the party's mode.
    fn set_party_mode(&mut self, mode: PartyMode);
    /// `_baduo_entrypoint_15`, `_17`, `_18`, `_20`: a second player leaves the first at a point; the
    /// yaw is used by the golden goliath's form only.
    fn split_off(&mut self, player: PlayerSlot, how: SplitOff, at: &Vec3, yaw: f32);
    /// `_baduo_entrypoint_19`: Mumbo's player goes and the first is played again.
    fn rejoin_after_mumbo(&mut self, player: PlayerSlot);
    /// `func_800A3970`: plays the hurt sound unless one played a short while ago; whether it did.
    fn hurt_sound(&mut self, player: PlayerSlot, sound: i32) -> bool;
    /// `_plsu_entrypoint_1`: the first slot in use with the transformation; `NONE` otherwise.
    fn slot_of_transformation(&mut self, who: TransformationId) -> PlayerSlot;
    /// `func_800F7B9C`: delivers an interrupt to the player of a slot.
    fn send_interrupt_to(&mut self, slot: PlayerSlot, code: InterruptId);
    /// `func_8010114C`: sends the egg's hit message (28) to the actor of a marker, with the sender's
    /// slot; its reply.
    fn send_egg_hit(&mut self, marker: MarkerId, sender: i32) -> i32;
    /// `func_80101180`: sends the message 112 (a player shot dead in a deathmatch) to every actor
    /// with the id.
    fn send_shot_dead(&mut self, actor_id: i32, argument: i32);
    /// `func_800F543C`: the bit of the player's transformation in the roster's mask (the original
    /// looks the player up in the roster by its slot).
    fn transformation_mask(&mut self, player: PlayerSlot) -> TransformationMask;
    /// `func_800EC398`: the position of a marker's prop, as floats.
    fn marker_position(&mut self, marker: MarkerId) -> Vec3;
    /// `func_80106790` and the id in its actor: the actor id of the actor of a marker.
    fn marker_actor_id(&mut self, marker: MarkerId) -> u32;
    /// `_basudie_entrypoint_1`: announces that the player died.
    fn announce_death(&mut self, player: PlayerSlot);
    /// `_basudie_entrypoint_0`: lets the death run.
    fn trigger_death(&mut self, player: PlayerSlot);
    /// `_bababykaz_entrypoint_14`: the clockwork Kazooie's input may go on.
    fn unlock_clockwork_input(&mut self, player: PlayerSlot);
}

/// What the default answers ask of the world: the states' look-ups and requests of this module
/// (the lifecycle's two classes, the state table's hooks), the random numbers of the death state,
/// and [`AnswerWorld`].
pub trait AnswerBounds: DroneBounds + EngineWorld + AnswerWorld {}
impl<W: DroneBounds + EngineWorld + AnswerWorld> AnswerBounds for W {}

/// The interrupt's arguments, copied (an arm that calls into the world reads them first).
pub(super) fn args<W: PlayersState>(world: &W, player: PlayerSlot) -> InterruptArgs {
    world.player(player).interrupt.args
}

/// The player's health changed by `delta` (`func_800A17A8`).
pub(super) fn change_health<W: AnswerBounds>(world: &mut W, player: PlayerSlot, delta: i32) {
    world.change_health(player, delta);
}

/// The player's health (`func_800A1718`).
pub(super) fn health<W: AnswerBounds>(world: &mut W, player: PlayerSlot) -> i32 {
    world.health(player)
}

/// Sets a flag of the player.
pub(super) fn set_flag<W: PlayersState>(world: &mut W, player: PlayerSlot, flag: PlayerFlagId) {
    world.player_mut(player).flags.set(flag);
}

/// The marker an arm needs of the interrupt.
///
/// # Panics
///
/// "answers: the interrupt carries no marker" where the original reads through the null marker
/// (glitch candidate).
pub(super) fn marker_of(args: &InterruptArgs) -> MarkerId {
    args.marker
        .expect("answers: the interrupt carries no marker")
}

/// Whether hits pass the player by (`func_8008DD90`).
pub(super) fn ignores_hits<W: PlayersState>(world: &W, player: PlayerSlot) -> bool {
    let players = world.players();
    world
        .player(player)
        .ignores_hits(&players.state_table, &players.form_data)
}

/// "Guarded" (the plan's word): the player is not invulnerable (the invulnerability's state is not
/// 3) and the state does not shrug hits off.
pub(super) fn guarded<W: PlayersState>(world: &W, player: PlayerSlot) -> bool {
    world.player(player).invulnerability.state() != 3 && !ignores_hits(world, player)
}

/// The slot of the player as the original passes it to the actors it messages.
pub(super) fn slot_word(player: PlayerSlot) -> i32 {
    player.0
}

/// The default answer of most states (`func_80099B94`): what the interrupt's code asks for (a hit
/// costs health and sets where it came from, a request stores a drone mode, a pick-up sets a flag),
/// then the reply and the next state. The code `FIRST_PERSON_EVENT` is the first person's own
/// affair and leaves the reply and the state alone.
#[doc(alias = "func_80099B94")]
pub fn answer_interrupt<W: AnswerBounds>(world: &mut W, player: PlayerSlot) {
    let code = world.player(player).state.interrupt();
    if code == InterruptId::FIRST_PERSON_EVENT {
        world.answer_first_person_interrupt(player);
        return;
    }
    let answer = view::answer_view(world, player, code)
        .or_else(|| drone::answer_drone(world, player, code))
        .or_else(|| hits::answer_bite(world, player, code))
        .or_else(|| hits::answer_knock(world, player, code))
        .or_else(|| hits::answer_hit(world, player, code))
        .or_else(|| hits::answer_death(world, player, code))
        .or_else(|| hits::answer_squash(world, player, code))
        .or_else(|| pair::answer_pair(world, player, code))
        .or_else(|| movement::answer_shoes(world, player, code))
        .or_else(|| movement::answer_movement(world, player, code))
        .or_else(|| movement::answer_control_lock(world, player, code))
        .or_else(|| items::answer_item(world, player, code))
        .or_else(|| items::answer_return_point(world, player, code))
        .unwrap_or(Answer::IGNORED);
    world.player_mut(player).state.set_reply(answer.reply);
    set_state(world, player, answer.next);
}

/// The interrupt hook of the states that can carry a thing (`func_8009AB78`): two codes of its
/// own, else the thing is let go and the default answer follows.
#[doc(alias = "func_8009AB78")]
pub fn answer_interrupt_carrying<W: AnswerBounds>(world: &mut W, player: PlayerSlot) {
    let transformation = world.player(player).common.transformation();
    let code = world.player(player).state.interrupt();
    let answer = if code == InterruptId::TALK {
        Answer::accepted(PlayerStateId::TALK)
    } else if code == InterruptId::DROP_CARRIED {
        let player_block = world.player(player);
        let may_hold = player_block.flags.is_clear(PlayerFlagId::FALL_HANDLED)
            && player_block
                .state_timers
                .is_done(PlayerStateTimerId::CARRY_COOLDOWN)
            && (transformation == TransformationId::BANJO_KAZOOIE
                || transformation == TransformationId::BANJO);
        if may_hold {
            let item = world.player(player).marker.carried_item();
            world.hold_item(player, item);
            Answer::ACCEPTED
        } else {
            Answer::IGNORED
        }
    } else {
        world.release_held(player);
        answer_interrupt(world, player);
        return;
    };
    // The state changes first, then the reply is stored (the reverse of the default answer).
    set_state(world, player, answer.next);
    world.player_mut(player).state.set_reply(answer.reply);
}

/// The interrupt hook of the states that take nothing now (`func_80099AA8`): five codes are
/// queued for a later frame, sixteen answered at once by the default answer, the rest ignored.
#[doc(alias = "func_80099AA8")]
pub fn answer_interrupt_later<W: AnswerBounds>(world: &mut W, player: PlayerSlot) {
    let code = world.player(player).state.interrupt();
    if [
        InterruptId::TIME_UP,
        InterruptId::KILLED_FROM_AHEAD,
        InterruptId::KILLED,
        InterruptId::TIME_UP_AGAIN,
        InterruptId::TIME_UP_KILLED,
    ]
    .contains(&code)
    {
        world.player_mut(player).interrupt.queue(code);
    } else if [
        InterruptId::MOUNT,
        InterruptId::HIT_UNGUARDED,
        InterruptId::CODE_32,
        InterruptId::HIT_FROM_MARKER_UNGUARDED,
        InterruptId::CLOCKWORK_RELEASED,
        InterruptId::CODE_62,
        InterruptId::CODE_63,
        InterruptId::FIRST_PERSON_FORBIDDEN,
        InterruptId::FIRST_PERSON_ALLOWED,
        InterruptId::BUBBLED_AGAIN,
        InterruptId::GIVE_ITEM,
        InterruptId::CODE_81,
        InterruptId::KNOCKBACK_ATTACKER,
        InterruptId::FALL_TO_DEATH,
        InterruptId::THROWN_HARD,
        InterruptId::SQUASH_ONLY,
    ]
    .contains(&code)
    {
        answer_interrupt(world, player);
        return;
    }
    world
        .player_mut(player)
        .state
        .set_reply(InterruptReply::IGNORED);
    set_state(world, player, PlayerStateId::NONE);
}

/// Stores where the last hit came from (`func_800995B8`): the hit's kind is set to 1 first, then
/// the origin is the interrupt's marker's prop, the interrupt's position, or a point ahead of the
/// main player (a hundred units along its yaw, at the height of its position), whose arm also
/// sets the hit's kind to the interrupt's second word.
///
/// # Panics
///
/// "answers: the interrupt carries no marker" for [`HitOrigin::Marker`] without a marker.
#[doc(alias = "func_800995B8")]
pub fn set_hit_origin<W: AnswerBounds>(world: &mut W, player: PlayerSlot, origin: HitOrigin) {
    world.player_mut(player).common.set_hit_kind(1);
    let args = args(world, player);
    match origin {
        HitOrigin::Marker => {
            let at = world.marker_position(marker_of(&args));
            world.player_mut(player).common.set_hit_origin(&at);
        }
        HitOrigin::Position => {
            world
                .player_mut(player)
                .common
                .set_hit_origin(&args.position);
        }
        HitOrigin::AheadOfMainPlayer => {
            let at = world.main_player_position();
            let yaw = world.main_player_yaw();
            let mut offset = Vec3::default();
            set_xz_direction_keep_y(&mut offset, yaw, 100.0);
            offset.y = 0.0;
            let ahead = Vec3::new(at.x + offset.x, at.y + offset.y, at.z + offset.z);
            let block = world.player_mut(player);
            block.common.set_hit_origin(&ahead);
            block.common.set_hit_kind(args.words[1]);
        }
    }
}

/// Brings the health down to 1 (or 0 when it is 1 or less); whether it stayed above 0
/// (`func_800996E0`).
#[doc(alias = "func_800996E0")]
pub fn drop_to_last_health<W: AnswerBounds>(world: &mut W, player: PlayerSlot) -> bool {
    let current = health(world, player);
    if current < 2 {
        change_health(world, player, current.wrapping_neg());
        false
    } else {
        change_health(world, player, 1_i32.wrapping_sub(current));
        true
    }
}

/// The state after a squash (`func_80099730`): the interrupt's first word is set to 0xD, the hit
/// comes from ahead of the main player, the health drops by one or to its last point, and the
/// state is the hurt state of the transformation, or its death state when no health is left.
#[doc(alias = "func_80099730")]
pub fn squashed_state<W: AnswerBounds>(
    world: &mut W,
    player: PlayerSlot,
    to_last_health: bool,
) -> PlayerStateId {
    world.player_mut(player).interrupt.set_word(0, 0xD);
    set_hit_origin(world, player, HitOrigin::AheadOfMainPlayer);
    if to_last_health {
        drop_to_last_health(world, player);
    } else {
        change_health(world, player, -1);
    }
    if health(world, player) != 0 {
        hurt_state(world, player)
    } else {
        death_state(world, player)
    }
}

/// A hit from a hundred units ahead of the player's own heading (`func_800997BC`): the origin is
/// there (the hit's kind is not touched), the health drops by one.
#[doc(alias = "func_800997BC")]
pub fn hit_from_ahead<W: AnswerBounds>(world: &mut W, player: PlayerSlot) {
    let block = world.player(player);
    let at = block.position.get();
    let yaw = block.yaw.get();
    let mut offset = Vec3::default();
    set_xz_direction(&mut offset, yaw, 100.0);
    let ahead = Vec3::new(at.x + offset.x, at.y + offset.y, at.z + offset.z);
    world.player_mut(player).common.set_hit_origin(&ahead);
    change_health(world, player, -1);
}

/// The state after a hit (`func_80099840`): the health is asked first, always; the hurt state
/// unless `death` is set or no health is left, else the death state.
#[doc(alias = "func_80099840")]
pub fn hurt_or_death_state<W: AnswerBounds>(
    world: &mut W,
    player: PlayerSlot,
    death: bool,
) -> PlayerStateId {
    let remaining = health(world, player);
    if !death && remaining != 0 {
        hurt_state(world, player)
    } else {
        death_state(world, player)
    }
}

/// The state of a player that mounts (`func_80099B54`): the actor id of the interrupt's marker
/// is kept as the actor the player rides, and the riding state follows from it.
#[doc(alias = "func_80099B54")]
pub fn mount_state<W: AnswerBounds>(world: &mut W, player: PlayerSlot) -> PlayerStateId {
    let marker = marker_of(&args(world, player));
    let id = world.marker_actor_id(marker);
    world.players_mut().handover.set_ride_actor(id);
    riding_state(world)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_answer_has_its_two_fields_free() {
        let state = PlayerStateId(0x42);
        assert_eq!(Answer::accepted(state).reply, InterruptReply::ACCEPTED);
        assert_eq!(Answer::accepted(state).next, state);
        assert_eq!(Answer::ignored_with(state).reply, InterruptReply::IGNORED);
        assert_eq!(Answer::ignored_with(state).next, state);
        assert_eq!(Answer::IGNORED.next, PlayerStateId::NONE);
        assert_eq!(Answer::ACCEPTED.reply, InterruptReply::ACCEPTED);
    }
}
