//! The glow at Mumbo's wand (`WandGlow`; TUs `ba/wandglow.c` of the overlay `bawandglow` and
//! `ch/wandglow.c` of the overlay `chwandglow`).
//!
//! While Mumbo charges his magic the player's block [`WandGlow`] asks for a glow actor (kind
//! 0x164) once the spawn that was deferred runs; the glow follows the wand's tip, rises, pulses
//! and fades out when it is told to. The block's side is the functions of `ba/wandglow.c`
//! ([`want_glow`], [`spawn_glow_later`], [`strike_with_wand`], [`drop_glow`], [`fade_glow`],
//! [`WandGlow::reset`], [`forget_glow`]); the actor's side is `ch/wandglow.c` ([`spawn_glow`],
//! [`delete_glow`], [`start_glow_fade`], [`glow_info`] and the kind's hooks).
//!
//! Provenance (R-6.2):
//! * `bawandglow_entrypoint_0` (the block's size) is dropped (G2, D-20): [`WandGlow`] carries the
//!   alias.
//! * The block's three fields are the original's floats at +0x00, the glow actor's pointer at
//!   +0x0C (a marker here, O14) and the flag byte at +0x10.
//! * The glow actor's local words 4 to 6 (+0x28, +0x2C, +0x30) are [`GlowState`]: the timer, the
//!   level (the alpha as 0 to 1) and the hook the actor's removal calls; the world keeps the
//!   block ([`GlowStates`], R-block). The actor's phase is the six bits of the state at +0x72, the
//!   territory's kind state.
//! * The actor's owner is the player's slot in the low nine bits of the ids word at +0x6C
//!   ([`ActorIds::wand_glow_owner`]).
//! * The glow's descriptor `D_80800410_chwandglow` (0x50 bytes, ROM) is made by [`glow_info`]
//!   from the hooks of this file; the rest of the descriptor is the content's.
//!
//! Equivalence decisions:
//! * `bawandglow_entrypoint_1` frees the slot's glow handle whenever the slot holds a player:
//!   it compares nothing with the glow it is handed (the plan's "if it is the one" is not in the
//!   code).
//! * `func_80800218_chwandglow` reads the level's source (the timer) before the timer's step.
//! * The K&R functions `chwandglow_entrypoint_1` and `_2` take the glow's marker from the
//!   caller's argument register; the port passes it (G5).

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::deferred::DeferredHook;
use crate::actors::framework::flags::ActorIds;
use crate::actors::framework::kind::{ActorId, ActorInfo};
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::world::{ActorWorld, AssetRef};
use crate::actors::player::{AnchorId, PlayerSlot, PlayersState};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::remap_clamped;
use bt_core::math::vec3::{self, Vec3};
use bt_core::time::countdown_step;
use bt_render::gfx::display_list::DisplayList;

/// T9. +0x148, `BaWandGlow` (0x14 bytes, `ba/wandglow.c`): the glow at Mumbo's wand. Owner: group T2; no other user.
#[doc(alias = "bawandglow_entrypoint_0")]
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WandGlow {
    pub position: Vec3, // +0x00
    /// +0x0C: the glow actor \[O4: one test, NULL; O14: the marker, not a pointer\].
    pub glow: Option<MarkerId>,
    /// +0x10 [O1: a `bool`; the writers store 0 or 1, the one reader tests it].
    pub wanted: bool,
}

impl WandGlow {
    /// Forgets the glow and clears the position (`bawandglow_entrypoint_6`).
    #[doc(alias = "bawandglow_entrypoint_6")]
    pub fn reset(&mut self) {
        self.wanted = false;
        self.glow = None;
        vec3::clear(&mut self.position);
    }
}

/// T3. The glow actor's phase, the territory's kind state (O2): the actor's update does something
/// for 2 to 5 and nothing for any other number.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GlowPhase(pub u8);

impl GlowPhase {
    /// The glow rises from nothing to its full level.
    pub const RISE: GlowPhase = GlowPhase(2);
    /// The glow pulses between two sizes.
    pub const PULSE: GlowPhase = GlowPhase(3);
    /// The glow fades out.
    pub const FADE: GlowPhase = GlowPhase(4);
    /// The glow is gone: the actor deletes itself.
    pub const GONE: GlowPhase = GlowPhase(5);
}

/// What the glow actor's removal calls: the glow's marker, the owner's slot (the actor itself is
/// handed as a third argument that the hook of the game ignores).
pub type GlowRemovedHook<W> = fn(&mut W, Option<MarkerId>, PlayerSlot);

/// T4. The glow actor's local words 4 to 6.
pub struct GlowState<W> {
    /// Word 4 (+0x28): the seconds the phase has left.
    pub timer: f32,
    /// Word 5 (+0x2C): the glow's level, 0 to 1; the draw's alpha.
    pub level: f32,
    /// Word 6 (+0x30): what the removal calls; `None` for the stored 0.
    pub on_removed: Option<GlowRemovedHook<W>>,
}

impl<W> Clone for GlowState<W> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<W> Copy for GlowState<W> {}

impl<W> Default for GlowState<W> {
    fn default() -> Self {
        GlowState {
            timer: 0.0,
            level: 0.0,
            on_removed: None,
        }
    }
}

impl ActorIds {
    /// The low nine bits of the word: the player the wand glow belongs to (the spawn stores the
    /// slot there, `ch/wandglow.c`).
    pub fn wand_glow_owner(self) -> u32 {
        self.0 & 0x1FF
    }

    /// Stores the owner: the low nine bits of `owner`, the rest of the word stays.
    pub fn set_wand_glow_owner(&mut self, owner: u32) {
        self.0 = (self.0 & !0x1FF) | (owner & 0x1FF);
    }
}

/// N2. The glow actor's id.
pub const WAND_GLOW_ACTOR: ActorId = ActorId(0x164);

/// The point of the player the glow sits at: the anchor 6 (the wand's tip).
const WAND_TIP_ANCHOR: AnchorId = AnchorId(6);
/// The kind the wand's strike hits with (a literal of the code).
const WAND_HIT: u16 = 0x27D;
/// The render mode the glow draws in.
const GLOW_RENDER_MODE: i32 = 2;

/// The seconds the glow rises (the start timer of [`GlowPhase::RISE`]).
const RISE_SECONDS: f32 = 0.4;
/// The most seconds the glow fades (the timer of [`GlowPhase::FADE`] at full level).
const FADE_SECONDS: f32 = 0.3;
/// A fade that would start at a zero timer starts at this instead.
const FADE_FLOOR: f32 = 0.01;
/// The size the glow pulses to.
const PULSE_SCALE: f32 = 0.75;

/// R-block. The state of the glow actors the world keeps (the hook in it is not a number of
/// the actor's bytes).
pub trait GlowStates: Sized {
    /// The state of the glow actor.
    fn glow_state(&self, glow: ActorIndex) -> &GlowState<Self>;
    /// The state of the glow actor, to change.
    fn glow_state_mut(&mut self, glow: ActorIndex) -> &mut GlowState<Self>;
}

/// What the block's functions (`ba/wandglow.c`) ask of the rest of the game: one call of the
/// original each (the original's callee in the method's doc). The calls into the other overlay
/// of the pair (`_chwandglow_entrypoint_0`, `_1` and `_2`) are here too; the world answers them
/// with [`spawn_glow`], [`delete_glow`] and [`start_glow_fade`].
pub trait WandGlowBlockServices: Sized {
    /// `_chbaddiesetup_entrypoint_1`. Queues a deferred call of a hook with the player's slot.
    fn defer_call(&mut self, hook: DeferredHook<Self>, player: PlayerSlot);
    /// `func_8008F880`. Where the actor of a marker is.
    fn glow_actor_position(&mut self, marker: MarkerId) -> Vec3;
    /// `func_8008EEC4`. The player's hit on everything within a radius of a point.
    fn strike_area(&mut self, player: PlayerSlot, point: &Vec3, radius: f32, kind: u16);
    /// `_chwandglow_entrypoint_0`. Spawns the glow actor of a player; `None` for no marker.
    fn spawn_glow_actor(
        &mut self,
        player: PlayerSlot,
        removed: GlowRemovedHook<Self>,
    ) -> Option<MarkerId>;
    /// `_chwandglow_entrypoint_1`. Deletes the glow actor of a marker (the second argument is
    /// the player the caller hands on and the callee does not read).
    fn delete_glow_actor(&mut self, marker: MarkerId, player: PlayerSlot);
    /// `_chwandglow_entrypoint_2`. Starts the glow actor's fade.
    fn fade_glow_actor(&mut self, marker: MarkerId);
}

/// What the glow actor's functions (`ch/wandglow.c`) ask of the rest of the game: one call of the
/// original each.
pub trait WandGlowActorServices: Sized {
    /// `func_800D8FF8`. The frame's time step in seconds.
    fn frame_delta(&mut self) -> f32;
    /// `func_800F5A00`. Where the player is.
    fn owner_position(&mut self, owner: PlayerSlot) -> Vec3;
    /// `func_800F5A2C`. A point of the player (the anchor's).
    fn owner_anchor(&mut self, owner: PlayerSlot, anchor: AnchorId) -> Vec3;
    /// `func_80108474` with the glow's actor id and yaw 0. Spawns the actor; `None` for none.
    fn spawn_glow_body(&mut self, position: &Vec3) -> Option<ActorIndex>;
    /// `func_800FFA88`. Marks the actor of a marker for deletion.
    fn delete_marker_actor(&mut self, marker: MarkerId);
    /// `func_80106790`. The actor of a marker.
    fn actor_of_marker(&mut self, marker: MarkerId) -> ActorIndex;
    /// `func_800DF410`. The environment alpha of the next draw.
    fn set_glow_alpha(&mut self, alpha: i32);
    /// `func_800DF830`. The render mode of the next draw.
    fn set_glow_render_mode(&mut self, mode: i32);
    /// `func_801039E4`. The model of the actor of a marker.
    fn glow_model(&mut self, marker: MarkerId) -> Option<AssetRef>;
    /// `func_800DE448`, with the bone 0. Draws the model.
    fn draw_glow_model(
        &mut self,
        position: &Vec3,
        rotation: &Vec3,
        scale: f32,
        model: Option<AssetRef>,
    );
}

/// The worlds the block's functions need.
pub trait WandGlowBlockBounds: PlayersState + WandGlowBlockServices {}

impl<W> WandGlowBlockBounds for W where W: PlayersState + WandGlowBlockServices {}

/// The worlds the glow actor's functions need.
pub trait WandGlowBounds: ActorWorld + GlowStates + WandGlowActorServices {}

impl<W> WandGlowBounds for W where W: ActorWorld + GlowStates + WandGlowActorServices {}

// ===================================================================== ba/wandglow.c

/// F7. The glow actor's removal hook (`bawandglow_entrypoint_1`): the slot's glow is forgotten.
/// The first argument (the glow's marker) is not read.
#[doc(alias = "bawandglow_entrypoint_1")]
pub fn forget_glow<W: PlayersState>(world: &mut W, _glow: Option<MarkerId>, player: PlayerSlot) {
    if world.players().in_use(player) {
        world.player_mut(player).wand_glow.glow = None;
    }
}

/// F7. The deferred spawn of the glow (`bawandglow_entrypoint_2`): the slot is word 0. If the
/// block still wants the glow, the glow actor is spawned with [`forget_glow`] as its removal
/// hook and the block keeps its marker.
///
/// # Panics
///
/// "wand glow: the deferred spawn finds no player" for an empty slot (the original reads through
/// NULL; a glitch candidate, Q-4dT2-10), and for a call without the slot's word.
#[doc(alias = "bawandglow_entrypoint_2")]
pub fn spawn_glow_later<W: WandGlowBlockBounds>(world: &mut W, words: &[u32]) {
    let slot = words
        .first()
        .copied()
        .expect("wand glow: the deferred spawn carries no slot");
    let player = PlayerSlot(slot as i32);
    let wanted = world
        .players()
        .get(player)
        .unwrap_or_else(|| {
            panic!("wand glow: the deferred spawn finds no player in the slot {slot}")
        })
        .wand_glow
        .wanted;
    if wanted {
        let glow = world.spawn_glow_actor(player, forget_glow::<W>);
        world.player_mut(player).wand_glow.glow = glow;
    }
}

/// F8. Moves the glow to the wand's tip and strikes around it (`bawandglow_entrypoint_3`): with
/// a glow the block's position is the glow's actor's, then the player hits everything within
/// `radius` of the block's position.
#[doc(alias = "bawandglow_entrypoint_3")]
pub fn strike_with_wand<W: WandGlowBlockBounds>(world: &mut W, player: PlayerSlot, radius: f32) {
    if let Some(glow) = world.player(player).wand_glow.glow {
        let position = world.glow_actor_position(glow);
        world.player_mut(player).wand_glow.position = position;
    }
    let point = world.player(player).wand_glow.position;
    world.strike_area(player, &point, radius, WAND_HIT);
}

/// F8. Asks for the glow (`bawandglow_entrypoint_4`): the block wants it and the spawn is deferred
/// with the player's slot.
#[doc(alias = "bawandglow_entrypoint_4")]
pub fn want_glow<W: WandGlowBlockBounds>(world: &mut W, player: PlayerSlot) {
    let this = world.player_mut(player);
    this.wand_glow.wanted = true;
    let slot = this.slot;
    world.defer_call(spawn_glow_later::<W>, slot);
}

/// F8. Lets the glow go (`bawandglow_entrypoint_5`): with a glow its actor is deleted; the block
/// no longer wants one and holds none.
#[doc(alias = "bawandglow_entrypoint_5")]
pub fn drop_glow<W: WandGlowBlockBounds>(world: &mut W, player: PlayerSlot) {
    if let Some(glow) = world.player(player).wand_glow.glow {
        world.delete_glow_actor(glow, player);
    }
    let block = &mut world.player_mut(player).wand_glow;
    block.wanted = false;
    block.glow = None;
}

/// F8. Starts the glow's fade-out (`bawandglow_entrypoint_7`), if there is a glow.
#[doc(alias = "bawandglow_entrypoint_7")]
pub fn fade_glow<W: WandGlowBlockBounds>(world: &mut W, player: PlayerSlot) {
    if let Some(glow) = world.player(player).wand_glow.glow {
        world.fade_glow_actor(glow);
    }
}

// ===================================================================== ch/wandglow.c

/// The actor's marker.
///
/// # Panics
///
/// If the actor has none.
fn marker_of<W: ActorWorld>(world: &W, glow: ActorIndex) -> MarkerId {
    world
        .actors()
        .get(glow)
        .marker
        .expect("wand glow: the glow actor has no marker")
}

/// F10. Draws the glow (`func_80800000_chwandglow`): at the owner's wand tip unless that is where
/// the owner is, upright, with the level as the alpha, in the render mode 2.
#[doc(alias = "func_80800000_chwandglow")]
pub fn glow_draw<W: WandGlowBounds>(world: &mut W, glow: ActorIndex, _list: &mut DisplayList) {
    let owner = PlayerSlot(world.actors().get(glow).ids.wand_glow_owner() as i32);
    let player_position = world.owner_position(owner);
    let tip = world.owner_anchor(owner, WAND_TIP_ANCHOR);
    if !vec3::equal(&player_position, &tip) {
        vec3::copy(&mut world.actors_mut().get_mut(glow).position, &tip);
    }
    let mut rotation = Vec3::ZERO;
    vec3::set(&mut rotation, 0.0, 0.0, 0.0);
    let level = world.glow_state(glow).level;
    world.set_glow_alpha(truncate_to_i32(remap_clamped(level, 0.0, 1.0, 0.0, 255.0)));
    world.set_glow_render_mode(GLOW_RENDER_MODE);
    let marker = marker_of(world, glow);
    let model = world.glow_model(marker);
    let (position, scale) = {
        let actor = world.actors().get(glow);
        (actor.position, actor.scale)
    };
    world.draw_glow_model(&position, &rotation, scale, model);
}

/// F10. The glow's removal (`func_808000E8_chwandglow`): calls the hook the spawn stored with the
/// glow's marker and the owner.
///
/// # Panics
///
/// "wand glow: no removed hook" if the actor has none (the original calls through NULL).
#[doc(alias = "func_808000E8_chwandglow")]
pub fn glow_on_remove<W: WandGlowBounds>(world: &mut W, glow: ActorIndex) {
    let actor = world.actors().get(glow);
    let (marker, owner) = (actor.marker, actor.ids.wand_glow_owner());
    let hook = world
        .glow_state(glow)
        .on_removed
        .expect("wand glow: no removed hook");
    hook(world, marker, PlayerSlot(owner as i32));
}

/// F10. Switches the glow to a phase and sets the phase's start values
/// (`func_8080011C_chwandglow`, K&R: the glow comes from the caller): rising starts at the full
/// timer and no level, pulsing at the full level and size, fading with a timer as long as the
/// level is high (never zero), gone with no level; the phase is stored last.
#[doc(alias = "func_8080011C_chwandglow")]
pub fn set_glow_phase<W: WandGlowBounds>(world: &mut W, glow: ActorIndex, phase: GlowPhase) {
    match phase {
        GlowPhase::RISE => {
            let state = world.glow_state_mut(glow);
            state.timer = RISE_SECONDS;
            state.level = 0.0;
        }
        GlowPhase::PULSE => {
            world.glow_state_mut(glow).level = 1.0;
            world.actors_mut().get_mut(glow).scale = 1.0;
        }
        GlowPhase::FADE => {
            world.actors_mut().get_mut(glow).scale = 1.0;
            let state = world.glow_state_mut(glow);
            state.timer = remap_clamped(state.level, 0.0, 1.0, 0.0, FADE_SECONDS);
            if state.timer == 0.0 {
                state.timer += FADE_FLOOR;
            }
        }
        GlowPhase::GONE => world.glow_state_mut(glow).level = 0.0,
        _ => {}
    }
    world
        .actors_mut()
        .get_mut(glow)
        .territory
        .set_kind_state(u32::from(phase.0));
}

/// F10. A frame of the glow (`func_80800218_chwandglow`): rising lifts the level as the timer runs
/// down and pulses when it is out; pulsing toggles the size; fading lowers the level and is gone
/// when the timer is out; gone deletes the actor.
#[doc(alias = "func_80800218_chwandglow")]
pub fn glow_update<W: WandGlowBounds>(world: &mut W, glow: ActorIndex) {
    let phase = GlowPhase(world.actors().get(glow).territory.kind_state() as u8);
    match phase {
        GlowPhase::RISE => {
            let timer = world.glow_state(glow).timer;
            world.glow_state_mut(glow).level = remap_clamped(timer, 0.0, RISE_SECONDS, 1.0, 0.0);
            if step_glow_timer(world, glow) {
                set_glow_phase(world, glow, GlowPhase::PULSE);
            }
        }
        GlowPhase::PULSE => {
            let actor = world.actors_mut().get_mut(glow);
            actor.scale = if actor.scale == 1.0 { PULSE_SCALE } else { 1.0 };
        }
        GlowPhase::FADE => {
            let timer = world.glow_state(glow).timer;
            world.glow_state_mut(glow).level = remap_clamped(timer, 0.0, FADE_SECONDS, 0.0, 1.0);
            if step_glow_timer(world, glow) {
                set_glow_phase(world, glow, GlowPhase::GONE);
            }
        }
        GlowPhase::GONE => {
            let marker = marker_of(world, glow);
            world.delete_marker_actor(marker);
        }
        _ => {}
    }
}

/// Counts the glow's timer down by the frame's time step (`func_800D9078`); true when it is out.
fn step_glow_timer<W: WandGlowBounds>(world: &mut W, glow: ActorIndex) -> bool {
    let mut timer = world.glow_state(glow).timer;
    let out = countdown_step(&mut timer, world.frame_delta());
    world.glow_state_mut(glow).timer = timer;
    out
}

/// F11. Spawns the glow at the player's wand tip (`chwandglow_entrypoint_0`): the owner is stored
/// in the actor's ids word, the removal hook in its state, the phase is [`GlowPhase::RISE`]; the
/// result is the actor's marker.
///
/// # Panics
///
/// "wand glow: the spawn made no actor" (the original stores through NULL; a glitch candidate,
/// Q-4dT2-10).
#[doc(alias = "chwandglow_entrypoint_0")]
pub fn spawn_glow<W: WandGlowBounds>(
    world: &mut W,
    player: PlayerSlot,
    removed: GlowRemovedHook<W>,
) -> Option<MarkerId> {
    let tip = world.owner_anchor(player, WAND_TIP_ANCHOR);
    let glow = world
        .spawn_glow_body(&tip)
        .expect("wand glow: the spawn made no actor");
    world
        .actors_mut()
        .get_mut(glow)
        .ids
        .set_wand_glow_owner(player.0 as u32);
    world.glow_state_mut(glow).on_removed = Some(removed);
    set_glow_phase(world, glow, GlowPhase::RISE);
    world.actors().get(glow).marker
}

/// F11. Deletes the glow of a marker (`chwandglow_entrypoint_1`, K&R: the marker comes from the
/// caller).
#[doc(alias = "chwandglow_entrypoint_1")]
pub fn delete_glow<W: WandGlowBounds>(world: &mut W, marker: MarkerId) {
    world.delete_marker_actor(marker);
}

/// F11. Starts the fade of the glow of a marker (`chwandglow_entrypoint_2`, K&R: the marker comes
/// from the caller).
#[doc(alias = "chwandglow_entrypoint_2")]
pub fn start_glow_fade<W: WandGlowBounds>(world: &mut W, marker: MarkerId) {
    let glow = world.actor_of_marker(marker);
    set_glow_phase(world, glow, GlowPhase::FADE);
}

/// F11. The glow's kind (`D_80800410_chwandglow`): its actor id and the hooks the code names; the
/// rest of the descriptor is the content's (the loader fills it).
#[doc(alias = "D_80800410_chwandglow")]
pub fn glow_info<W: WandGlowBounds>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: WAND_GLOW_ACTOR,
        update: Some(glow_update::<W>),
        draw: Some(glow_draw::<W>),
        on_remove: Some(glow_on_remove::<W>),
        ..ActorInfo::default()
    }
}

/// F11. The getter of the glow's descriptor (`chwandglow_entrypoint_3`).
#[doc(alias = "chwandglow_entrypoint_3")]
pub fn wand_glow_entry<W: WandGlowBounds>() -> ActorInfo<W> {
    glow_info()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::framework::array::Actor;
    use crate::actors::framework::kind::KindRef;
    use crate::actors::framework::world::Framework;
    use crate::actors::player::{Player, Players};
    use bt_render::animation::{AnimationEvaluator, PoseBuffers, PoseHandle};

    /// The block's world: a roster, and what the services were asked, in order.
    #[derive(Default)]
    struct BlockWorld {
        players: Players<BlockWorld>,
        calls: Vec<String>,
        spawned: Option<MarkerId>,
        glow_at: Vec3,
    }

    impl PoseBuffers for BlockWorld {
        type Buffer = ();
        fn allocate_pose(&mut self) -> PoseHandle {
            unreachable!()
        }
        fn release_pose(&mut self, _: PoseHandle) {
            unreachable!()
        }
        fn pose_buffer(&mut self, _: PoseHandle) -> Self::Buffer {
            unreachable!()
        }
        fn reset_pose_to_identity(&mut self, _: Self::Buffer) {
            unreachable!()
        }
        fn blend_poses(&mut self, _: Self::Buffer, _: Self::Buffer, _: Self::Buffer, _: f32) {
            unreachable!()
        }
    }

    impl AnimationEvaluator for BlockWorld {
        type Asset = ();
        fn animation_asset(&mut self, _: i16) -> Self::Asset {
            unreachable!()
        }
        fn evaluate_animation(&mut self, _: Self::Asset, _: f32, _: bool, _: Self::Buffer) {
            unreachable!()
        }
    }

    impl PlayersState for BlockWorld {
        fn players(&self) -> &Players<Self> {
            &self.players
        }
        fn players_mut(&mut self) -> &mut Players<Self> {
            &mut self.players
        }
    }

    impl WandGlowBlockServices for BlockWorld {
        fn defer_call(&mut self, hook: DeferredHook<Self>, player: PlayerSlot) {
            assert!(std::ptr::fn_addr_eq(
                hook,
                spawn_glow_later::<Self> as DeferredHook<Self>
            ));
            self.calls.push(format!("defer {}", player.0));
        }
        fn glow_actor_position(&mut self, marker: MarkerId) -> Vec3 {
            self.calls.push(format!("position {}", marker.0));
            self.glow_at
        }
        fn strike_area(&mut self, player: PlayerSlot, point: &Vec3, radius: f32, kind: u16) {
            self.calls.push(format!(
                "strike {} {} {} {radius} {kind:#X}",
                player.0, point.x, point.y
            ));
        }
        fn spawn_glow_actor(
            &mut self,
            player: PlayerSlot,
            removed: GlowRemovedHook<Self>,
        ) -> Option<MarkerId> {
            assert!(std::ptr::fn_addr_eq(
                removed,
                forget_glow::<Self> as GlowRemovedHook<Self>
            ));
            self.calls.push(format!("spawn {}", player.0));
            self.spawned
        }
        fn delete_glow_actor(&mut self, marker: MarkerId, player: PlayerSlot) {
            self.calls.push(format!("delete {} {}", marker.0, player.0));
        }
        fn fade_glow_actor(&mut self, marker: MarkerId) {
            self.calls.push(format!("fade {}", marker.0));
        }
    }

    fn block_world(slots: &[i32]) -> BlockWorld {
        let mut world = BlockWorld::default();
        for &slot in slots {
            world.players.slots[slot as usize] = Some(Box::new(Player::new(PlayerSlot(slot))));
        }
        world
    }

    #[test]
    fn wanting_the_glow_defers_the_spawn_with_the_slot() {
        let mut world = block_world(&[2]);
        want_glow(&mut world, PlayerSlot(2));
        assert!(world.player(PlayerSlot(2)).wand_glow.wanted);
        assert_eq!(world.calls, ["defer 2"]);
    }

    #[test]
    fn the_deferred_spawn_keeps_the_marker_only_while_the_glow_is_wanted() {
        let mut world = block_world(&[1]);
        world.spawned = Some(MarkerId(9));
        spawn_glow_later(&mut world, &[1]);
        assert!(world.calls.is_empty());
        world.player_mut(PlayerSlot(1)).wand_glow.wanted = true;
        spawn_glow_later(&mut world, &[1]);
        assert_eq!(world.calls, ["spawn 1"]);
        assert_eq!(
            world.player(PlayerSlot(1)).wand_glow.glow,
            Some(MarkerId(9))
        );
        // A spawn that made no marker clears the block's.
        world.spawned = None;
        spawn_glow_later(&mut world, &[1]);
        assert_eq!(world.player(PlayerSlot(1)).wand_glow.glow, None);
    }

    #[test]
    #[should_panic(expected = "the deferred spawn finds no player in the slot 4")]
    fn the_deferred_spawn_of_an_empty_slot_panics() {
        spawn_glow_later(&mut block_world(&[0]), &[4]);
    }

    #[test]
    fn the_removal_hook_clears_the_glow_of_a_present_player_only() {
        let mut world = block_world(&[0]);
        world.player_mut(PlayerSlot(0)).wand_glow.glow = Some(MarkerId(3));
        forget_glow(&mut world, Some(MarkerId(7)), PlayerSlot(5));
        forget_glow(&mut world, Some(MarkerId(7)), PlayerSlot(-1));
        forget_glow(&mut world, Some(MarkerId(7)), PlayerSlot(8));
        assert_eq!(
            world.player(PlayerSlot(0)).wand_glow.glow,
            Some(MarkerId(3))
        );
        // The marker it is handed is not compared with the block's.
        forget_glow(&mut world, Some(MarkerId(7)), PlayerSlot(0));
        assert_eq!(world.player(PlayerSlot(0)).wand_glow.glow, None);
    }

    #[test]
    fn striking_follows_the_glow_actor_when_there_is_one() {
        let mut world = block_world(&[0]);
        world.glow_at = Vec3::new(5.0, 6.0, 7.0);
        world.player_mut(PlayerSlot(0)).wand_glow.position = Vec3::new(1.0, 2.0, 3.0);
        strike_with_wand(&mut world, PlayerSlot(0), 40.0);
        assert_eq!(world.calls, ["strike 0 1 2 40 0x27D"]);
        world.calls.clear();
        world.player_mut(PlayerSlot(0)).wand_glow.glow = Some(MarkerId(4));
        strike_with_wand(&mut world, PlayerSlot(0), 40.0);
        assert_eq!(world.calls, ["position 4", "strike 0 5 6 40 0x27D"]);
        assert_eq!(
            world.player(PlayerSlot(0)).wand_glow.position,
            Vec3::new(5.0, 6.0, 7.0)
        );
    }

    #[test]
    fn dropping_the_glow_deletes_its_actor_and_clears_the_block() {
        let mut world = block_world(&[3]);
        {
            let block = &mut world.player_mut(PlayerSlot(3)).wand_glow;
            block.wanted = true;
            block.glow = Some(MarkerId(2));
        }
        drop_glow(&mut world, PlayerSlot(3));
        assert_eq!(world.calls, ["delete 2 3"]);
        let block = &world.player(PlayerSlot(3)).wand_glow;
        assert!(!block.wanted && block.glow.is_none());
        // Without a glow only the flag is cleared.
        world.player_mut(PlayerSlot(3)).wand_glow.wanted = true;
        drop_glow(&mut world, PlayerSlot(3));
        assert_eq!(world.calls.len(), 1);
        assert!(!world.player(PlayerSlot(3)).wand_glow.wanted);
    }

    #[test]
    fn fading_asks_the_glow_actor_only_when_there_is_one() {
        let mut world = block_world(&[0]);
        fade_glow(&mut world, PlayerSlot(0));
        assert!(world.calls.is_empty());
        world.player_mut(PlayerSlot(0)).wand_glow.glow = Some(MarkerId(6));
        fade_glow(&mut world, PlayerSlot(0));
        assert_eq!(world.calls, ["fade 6"]);
    }

    #[test]
    fn resetting_the_block_clears_everything() {
        let mut block = WandGlow {
            position: Vec3::new(1.0, 2.0, 3.0),
            glow: Some(MarkerId(1)),
            wanted: true,
        };
        block.reset();
        assert_eq!(block, WandGlow::default());
    }

    #[test]
    fn the_owner_is_the_low_nine_bits_of_the_ids_word() {
        let mut ids = ActorIds(0xFFFF_FE00);
        ids.set_wand_glow_owner(0x1_0003);
        assert_eq!(ids.wand_glow_owner(), 3);
        assert_eq!(ids.0, 0xFFFF_FE03);
    }

    /// The actor's world: one glow actor and the stubs' answers; the calls are recorded.
    struct GlowWorld {
        framework: Framework,
        state: GlowState<GlowWorld>,
        delta: f32,
        calls: Vec<String>,
        spawn_at: Option<ActorIndex>,
    }

    impl GlowWorld {
        fn new(delta: f32) -> Self {
            let actor = Actor {
                marker: Some(MarkerId(1)),
                ..Actor::default()
            };
            GlowWorld {
                framework: Framework {
                    actors: crate::actors::framework::array::Actors::from_actors(vec![actor]),
                    ..Framework::default()
                },
                state: GlowState::default(),
                delta,
                calls: Vec::new(),
                spawn_at: Some(ActorIndex(0)),
            }
        }

        fn phase(&self) -> u32 {
            self.framework
                .actors
                .get(ActorIndex(0))
                .territory
                .kind_state()
        }
    }

    impl ActorWorld for GlowWorld {
        fn framework(&self) -> &Framework {
            &self.framework
        }
        fn framework_mut(&mut self) -> &mut Framework {
            &mut self.framework
        }
        fn kind_info(&mut self, _: KindRef) -> &ActorInfo<Self> {
            unreachable!()
        }
        fn kind_of(&mut self, _: ActorId) -> Option<KindRef> {
            unreachable!()
        }
    }

    impl GlowStates for GlowWorld {
        fn glow_state(&self, _: ActorIndex) -> &GlowState<Self> {
            &self.state
        }
        fn glow_state_mut(&mut self, _: ActorIndex) -> &mut GlowState<Self> {
            &mut self.state
        }
    }

    impl WandGlowActorServices for GlowWorld {
        fn frame_delta(&mut self) -> f32 {
            self.delta
        }
        fn owner_position(&mut self, owner: PlayerSlot) -> Vec3 {
            self.calls.push(format!("owner {}", owner.0));
            Vec3::new(1.0, 1.0, 1.0)
        }
        fn owner_anchor(&mut self, owner: PlayerSlot, anchor: AnchorId) -> Vec3 {
            self.calls.push(format!("anchor {} {}", owner.0, anchor.0));
            Vec3::new(1.0, 1.0, 1.0)
        }
        fn spawn_glow_body(&mut self, _: &Vec3) -> Option<ActorIndex> {
            self.calls.push("spawn".to_string());
            self.spawn_at
        }
        fn delete_marker_actor(&mut self, marker: MarkerId) {
            self.calls.push(format!("delete {}", marker.0));
        }
        fn actor_of_marker(&mut self, _: MarkerId) -> ActorIndex {
            ActorIndex(0)
        }
        fn set_glow_alpha(&mut self, alpha: i32) {
            self.calls.push(format!("alpha {alpha}"));
        }
        fn set_glow_render_mode(&mut self, mode: i32) {
            self.calls.push(format!("mode {mode}"));
        }
        fn glow_model(&mut self, _: MarkerId) -> Option<AssetRef> {
            Some(AssetRef(7))
        }
        fn draw_glow_model(&mut self, _: &Vec3, _: &Vec3, scale: f32, model: Option<AssetRef>) {
            self.calls.push(format!("draw {scale} {model:?}"));
        }
    }

    fn noted_removal(world: &mut GlowWorld, marker: Option<MarkerId>, owner: PlayerSlot) {
        world.calls.push(format!("removed {marker:?} {}", owner.0));
    }

    #[test]
    fn spawning_stores_the_owner_the_hook_and_starts_rising() {
        let mut world = GlowWorld::new(0.0);
        let marker = spawn_glow(&mut world, PlayerSlot(5), noted_removal);
        assert_eq!(marker, Some(MarkerId(1)));
        assert_eq!(world.calls, ["anchor 5 6", "spawn"]);
        let actor = world.framework.actors.get(ActorIndex(0));
        assert_eq!(actor.ids.wand_glow_owner(), 5);
        assert_eq!(world.phase(), 2);
        assert_eq!((world.state.timer, world.state.level), (0.4, 0.0));
        assert!(world.state.on_removed.is_some());
    }

    #[test]
    #[should_panic(expected = "wand glow: the spawn made no actor")]
    fn a_spawn_without_an_actor_panics() {
        let mut world = GlowWorld::new(0.0);
        world.spawn_at = None;
        spawn_glow(&mut world, PlayerSlot(0), noted_removal);
    }

    #[test]
    fn the_removal_calls_the_stored_hook_with_the_marker_and_the_owner() {
        let mut world = GlowWorld::new(0.0);
        spawn_glow(&mut world, PlayerSlot(6), noted_removal);
        world.calls.clear();
        glow_on_remove(&mut world, ActorIndex(0));
        assert_eq!(world.calls, ["removed Some(MarkerId(1)) 6"]);
    }

    #[test]
    #[should_panic(expected = "wand glow: no removed hook")]
    fn the_removal_without_a_hook_panics() {
        glow_on_remove(&mut GlowWorld::new(0.0), ActorIndex(0));
    }

    #[test]
    fn the_phases_set_their_start_values() {
        let mut world = GlowWorld::new(0.0);
        set_glow_phase(&mut world, ActorIndex(0), GlowPhase::PULSE);
        assert_eq!((world.state.level, world.phase()), (1.0, 3));
        assert_eq!(world.framework.actors.get(ActorIndex(0)).scale, 1.0);
        // Fading from half the level: half the seconds.
        world.state.level = 0.5;
        set_glow_phase(&mut world, ActorIndex(0), GlowPhase::FADE);
        assert_eq!((world.state.timer, world.phase()), (0.15, 4));
        // A fade that starts at no level starts at the floor instead of 0.
        world.state.level = 0.0;
        set_glow_phase(&mut world, ActorIndex(0), GlowPhase::FADE);
        assert_eq!(world.state.timer, 0.01);
        set_glow_phase(&mut world, ActorIndex(0), GlowPhase::GONE);
        assert_eq!((world.state.level, world.phase()), (0.0, 5));
        // A number no phase handles is only stored.
        world.state.level = 0.8;
        set_glow_phase(&mut world, ActorIndex(0), GlowPhase(1));
        assert_eq!((world.state.level, world.phase()), (0.8, 1));
    }

    #[test]
    fn rising_lifts_the_level_and_pulses_when_the_timer_is_out() {
        let mut world = GlowWorld::new(0.2);
        spawn_glow(&mut world, PlayerSlot(0), noted_removal);
        glow_update(&mut world, ActorIndex(0));
        // The level comes from the timer before the step.
        assert_eq!(world.state.level, 0.0);
        assert_eq!(world.phase(), 2);
        assert!(world.state.timer < 0.4);
        glow_update(&mut world, ActorIndex(0));
        assert!(world.state.level > 0.0);
        glow_update(&mut world, ActorIndex(0));
        assert_eq!(world.phase(), 3);
        assert_eq!(world.state.level, 1.0);
    }

    #[test]
    fn pulsing_toggles_the_size() {
        let mut world = GlowWorld::new(0.0);
        set_glow_phase(&mut world, ActorIndex(0), GlowPhase::PULSE);
        glow_update(&mut world, ActorIndex(0));
        assert_eq!(world.framework.actors.get(ActorIndex(0)).scale, 0.75);
        glow_update(&mut world, ActorIndex(0));
        assert_eq!(world.framework.actors.get(ActorIndex(0)).scale, 1.0);
    }

    #[test]
    fn the_fade_ends_in_gone_and_gone_deletes_the_actor() {
        let mut world = GlowWorld::new(1.0);
        world.state.level = 1.0;
        set_glow_phase(&mut world, ActorIndex(0), GlowPhase::FADE);
        glow_update(&mut world, ActorIndex(0));
        assert_eq!(world.phase(), 5);
        assert!(world.calls.is_empty());
        glow_update(&mut world, ActorIndex(0));
        assert_eq!(world.calls, ["delete 1"]);
    }

    #[test]
    fn the_draw_follows_the_wand_tip_unless_the_owner_is_there() {
        let mut world = GlowWorld::new(0.0);
        world.state.level = 0.5;
        glow_draw(&mut world, ActorIndex(0), &mut DisplayList::default());
        // The owner and the tip are the same point: the actor stays where it is.
        assert_eq!(
            world.framework.actors.get(ActorIndex(0)).position,
            Vec3::ZERO
        );
        assert_eq!(
            world.calls,
            [
                "owner 0",
                "anchor 0 6",
                "alpha 127",
                "mode 2",
                "draw 0 Some(AssetRef(7))"
            ]
        );
    }

    #[test]
    fn deleting_and_fading_go_through_the_marker() {
        let mut world = GlowWorld::new(0.0);
        delete_glow(&mut world, MarkerId(1));
        assert_eq!(world.calls, ["delete 1"]);
        start_glow_fade(&mut world, MarkerId(1));
        assert_eq!(world.phase(), 4);
    }

    #[test]
    fn the_descriptor_names_the_glow_and_its_hooks() {
        let info = wand_glow_entry::<GlowWorld>();
        assert_eq!(info.actor_id, WAND_GLOW_ACTOR);
        assert!(info.update.is_some() && info.draw.is_some() && info.on_remove.is_some());
    }
}
