//! The player's link to an actor that drives it.
//!
//! Declared by wave 4c's step K0-D; wave 4c's rest of `g2/spawn` ports the functions
//! (`overlays/ba/attach.c`): the block's methods ([`PlayerAttach::is_attached`], [`attach`],
//! [`clear`], [`detach`]) and the two that call the hook ([`release_attach`],
//! [`send_attach_event`]). The size getter `baattach_entrypoint_0` is dropped (D-20).
//!
//! [`attach`]: PlayerAttach::attach
//! [`clear`]: PlayerAttach::clear
//! [`detach`]: PlayerAttach::detach
//!
//! Equivalence decisions:
//! - The hook is called without a test whenever the id is not 0 (the original does): a `None`
//!   hook with an id set panics. `attach` stores both together, so the case is unreachable.
//! - `baattach_entrypoint_2` returns 1 and no caller reads it (O13): `attach` returns nothing.

use crate::actors::player::{PlayerSlot, PlayersState};

/// The hook a player forwards events to: the id, the event and two arguments.
pub type AttachHook<W> = fn(&mut W, i32, i32, i32, i32);

/// The player's link to an actor that drives it (+0x08, `BaAttach`): the actor's id and the
/// hook the states forward events to.
pub struct PlayerAttach<W> {
    pub id: i32,
    /// The hook (id, event, two arguments). `ep6` calls it whenever the id is not 0, with no
    /// test of the hook [O4 does not apply: `None` with an id is a panic, spawn.md §3].
    pub on_event: Option<AttachHook<W>>,
}

impl<W> Default for PlayerAttach<W> {
    /// The block as the original's allocation leaves it (zeroed; step K0-E).
    fn default() -> Self {
        Self {
            id: Default::default(),
            on_event: Default::default(),
        }
    }
}

/// The event the player's free sends the hook (the actor lets the player go).
pub const ATTACH_EVENT_RELEASE: i32 = 3;

impl<W> PlayerAttach<W> {
    /// Whether an actor drives the player (`baattach_entrypoint_1`, `_baattach_entrypoint_1`).
    #[doc(alias = "baattach_entrypoint_1")]
    #[doc(alias = "_baattach_entrypoint_1")]
    pub fn is_attached(&self) -> bool {
        self.id != 0
    }

    /// Links the player to an actor: its id and the hook for events
    /// (`baattach_entrypoint_2`, `_baattach_entrypoint_2`; the original returns 1, nobody reads
    /// it).
    #[doc(alias = "baattach_entrypoint_2")]
    #[doc(alias = "_baattach_entrypoint_2")]
    #[doc(alias = "func_800F4950")]
    pub fn attach(&mut self, id: i32, hook: AttachHook<W>) {
        self.id = id;
        self.on_event = Some(hook);
    }

    /// Clears the id and leaves the hook (`baattach_entrypoint_4`, `_baattach_entrypoint_4`; the
    /// init step).
    #[doc(alias = "baattach_entrypoint_4")]
    #[doc(alias = "_baattach_entrypoint_4")]
    pub fn clear(&mut self) {
        self.id = 0;
    }

    /// Unlinks the player when an actor drives it, leaving the hook (`baattach_entrypoint_5`,
    /// `_baattach_entrypoint_5`; the original's second argument is unused).
    #[doc(alias = "baattach_entrypoint_5")]
    #[doc(alias = "_baattach_entrypoint_5")]
    #[doc(alias = "func_800F4F98")]
    pub fn detach(&mut self) {
        if self.id != 0 {
            self.id = 0;
        }
    }
}

/// Lets the actor that drives the player know the player is freed (`baattach_entrypoint_3`,
/// `_baattach_entrypoint_3`; the free step): [`send_attach_event`] with the event 3.
#[doc(alias = "baattach_entrypoint_3")]
#[doc(alias = "_baattach_entrypoint_3")]
pub fn release_attach<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    send_attach_event(world, player, ATTACH_EVENT_RELEASE, 0, 0);
}

/// Forwards an event to the actor that drives the player: the hook gets the id, the event and
/// the two arguments (`baattach_entrypoint_6`, `_baattach_entrypoint_6`); nothing when no actor
/// drives the player.
///
/// # Panics
///
/// "send_attach_event: the id N has no hook" (glitch candidate, unreachable: `attach` stores both).
#[doc(alias = "baattach_entrypoint_6")]
#[doc(alias = "_baattach_entrypoint_6")]
pub fn send_attach_event<W: PlayersState>(
    world: &mut W,
    player: PlayerSlot,
    event: i32,
    a: i32,
    b: i32,
) {
    let attach = &world.player(player).attach;
    let id = attach.id;
    if id != 0 {
        let hook = attach
            .on_event
            .unwrap_or_else(|| panic!("send_attach_event: the id {id} has no hook"));
        hook(world, id, event, a, b);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::player::{Player, Players};
    use bt_render::animation::{AnimationEvaluator, PoseBuffers, PoseHandle};

    /// A world with one player that logs the events its hook receives.
    #[derive(Default)]
    struct Probe {
        players: Players<Probe>,
        log: Vec<(i32, i32, i32, i32)>,
    }

    impl PoseBuffers for Probe {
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

    impl AnimationEvaluator for Probe {
        type Asset = ();
        fn animation_asset(&mut self, _: i16) -> Self::Asset {
            unreachable!()
        }
        fn evaluate_animation(&mut self, _: Self::Asset, _: f32, _: bool, _: Self::Buffer) {
            unreachable!()
        }
    }

    impl PlayersState for Probe {
        fn players(&self) -> &Players<Self> {
            &self.players
        }
        fn players_mut(&mut self) -> &mut Players<Self> {
            &mut self.players
        }
    }

    fn record(world: &mut Probe, id: i32, event: i32, a: i32, b: i32) {
        world.log.push((id, event, a, b));
    }

    fn probe() -> Probe {
        let mut world = Probe::default();
        world.players.slots[0] = Some(Box::new(Player::new(PlayerSlot(0))));
        world
    }

    #[test]
    fn a_fresh_block_is_not_attached() {
        let world = probe();
        assert!(!world.player(PlayerSlot(0)).attach.is_attached());
    }

    #[test]
    fn attach_stores_the_id_and_the_hook_and_clear_keeps_the_hook() {
        let mut world = probe();
        let attach = &mut world.players.slots[0].as_mut().unwrap().attach;
        attach.attach(7, record);
        assert!(attach.is_attached());
        attach.clear();
        assert!(!attach.is_attached());
        assert!(attach.on_event.is_some());
    }

    #[test]
    fn detach_clears_the_id_and_does_nothing_without_one() {
        let mut attach = PlayerAttach::<Probe>::default();
        attach.detach();
        assert_eq!(attach.id, 0);
        attach.attach(-3, record);
        attach.detach();
        assert_eq!(attach.id, 0);
        assert!(attach.on_event.is_some());
    }

    #[test]
    fn an_event_reaches_the_hook_with_the_id_and_both_arguments() {
        let mut world = probe();
        world.players.slots[0]
            .as_mut()
            .unwrap()
            .attach
            .attach(5, record);
        send_attach_event(&mut world, PlayerSlot(0), 9, -1, 2);
        assert_eq!(world.log, [(5, 9, -1, 2)]);
    }

    #[test]
    fn no_event_without_an_id() {
        let mut world = probe();
        let attach = &mut world.players.slots[0].as_mut().unwrap().attach;
        attach.attach(5, record);
        attach.clear();
        send_attach_event(&mut world, PlayerSlot(0), 9, 0, 0);
        assert!(world.log.is_empty());
    }

    #[test]
    fn the_release_is_the_event_three_with_zero_arguments() {
        let mut world = probe();
        world.players.slots[0]
            .as_mut()
            .unwrap()
            .attach
            .attach(4, record);
        release_attach(&mut world, PlayerSlot(0));
        assert_eq!(world.log, [(4, ATTACH_EVENT_RELEASE, 0, 0)]);
    }

    #[test]
    #[should_panic(expected = "send_attach_event: the id 6 has no hook")]
    fn an_id_without_a_hook_is_a_panic() {
        let mut world = probe();
        world.players.slots[0].as_mut().unwrap().attach.id = 6;
        send_attach_event(&mut world, PlayerSlot(0), 1, 0, 0);
    }
}
