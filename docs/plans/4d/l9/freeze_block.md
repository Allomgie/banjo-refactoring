# Plan: bt_game_core::subsystems::combat::freeze (from overlays/su/freezy.c and overlays/ch/freezy.c, decomp dd255b2)

Group-wide questions: `combat.md` §11 (this unit adds Q-4dL9-12 to
Q-4dL9-15 there). Progress note: top of `combat.md`. The chunk ice
(`ch/newfreezy.c`) is U4, `freeze_chunks.md`, in the same module.

## 1. Summary

The freeze: a hit with ice (the hit's reaction in `apply_hit`, the
coaster's walker and flyer hits) freezes an actor: its animation stops,
it is no longer collidable, it gets message 3 and a sound, and a deferred
call puts ice around it: first the chunk ice of U4 (one chunk per bone),
else the ice block (actor 0x363), a cube scaled to the actor's size. The
ice holds the frozen actor through a link (4a g3's `TrackedActor`, data
block 1), saves its target classes and narrows them to class 0, deflects
what comes near (`physics::deflect`), sparkles, and after 6 to 10 seconds
shatters (sound, particles, a flash) and releases the actor (message 4).
A touch shatters it at once (an egg that touched it is finished), a
strike restarts the thaw time, a shot passes the hit on to the frozen
actor with the ice as the attacker. `su/freezy.c` holds the service
functions both ice kinds share; `ch/freezy.c` the block kind and the
freeze's entry point.

Shape: a module of free functions generic over the world (`FreezeEnv`);
the block is a core kind in stage F's form (descriptor function, private
hooks, K2 of 5-0), registered from the core's list. No state of its own
but ROM references (`Combat::freeze`, S-L9-1). The link lives in the
ice's data block 1 as 4a g3's record; the actor fields it uses keep
their owners' names (§8).

## 2. Contract (ids C)

| Id | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `sufreezy_entrypoint_0` (no caller found but `_1`), `_1` [D: called without an argument; the assembly passes the caller's first register through: the ice actor] (the first updates of both ice kinds) | w the actor's `timer` (+0x58) | `Rng::next_float_in(6, 10)` | none | – | none | the ice actor | – | – |
| C2 | `chfreezy_entrypoint_0` (the getter; `ge/markersDll`'s table names it) | – | – | none | the descriptor's address | none | – | the descriptor from `block_info` (K2) | – |
| C3 | `func_8080000C_chfreezy` (descriptor: first update +0x34) | w `timer`, `scale` | C1 | none | – | none | – | – | – |
| C4 | `func_8080003C_chfreezy` (C6's touch and shot), U4's `func_80800068_chnewfreezy` (a copy) | r the link (block 1), presentation bits 23..20 | `TrackedActor::actor`; 4a g3 `set_target_classes(frozen, saved)` | none | the saved four bits as a mask | none | a frozen actor gone: the link gives `None` and 4a's setter reads through it (G6's form: panic) | – | – |
| C5 | `func_80800080_chfreezy` (descriptor: update +0x0C) | r link, lifecycle bit 17 of both, the frozen actor's presentation bit 2, `scale`, `target_pitch`, `timer`, position; w `scale`, `timer` | `TrackedActor::actor`; C12 (release and remove, twice); `approach`; `physics::deflect::deflect_around` (U6); C11; `step_timer`; C15 (16 pieces) | none | – | none | – | – | – |
| C6 | `func_80800190_chfreezy` (descriptor: message hook +0x40) | the message, its argument | `TOUCHED`: C4, C16, C15 (16), C12. `STRUCK`: C17. `SHOT`: C4, C18, C15 (16), `mark_for_deletion`. `ACTIVATED`: `TrackedActor::validate`, `mark_for_deletion` when it fails | none | the reply: 1 for the four, 0 else (`ACTIVATED` too: 1) | none | any message; the argument is a marker word (4a's Q-g3-12) | – | – |
| C7 | `chfreezy_entrypoint_1` (`apply_hit`'s reaction, U1; `su/coaster/fly.c`, `su/coaster/hit.c`) | r lifecycle bit 17, behaviour bit 24, presentation bit 2; w bit 24 (cleared), bit 2 (set) | resisted: `play_one_shot` (the actor's position, the resist sound). Else: `Actor::freeze_animation(true)`; `set_collidable(false)`; `send_message(STAND_DOWN)`; C14; 4a g2 `DeferredCalls::push(C8, [marker, 0, x, y, z])` | none | the point's three halfwords, sign-extended into words | none | an actor with a marker; any point | the point as three `s16` | – |
| C8 | `chfreezy_entrypoint_2` (a deferred call pushed by C7) | r frozen actor; w the ice's presentation bits 23..20, the frozen marker's target classes | `actor_of_marker`; U4's `spawn_chunk_ice`; when it gives none `spawn_at_actor(0x363, frozen)`; else `actor_of_marker` again; then with an ice: `TrackedActor::track`, C9, `target_classes(frozen)`, `set_target_classes(frozen, class 0 only)` | none | the five words | **the saved mask keeps its low four bits** (G9) | `snap` 0 from C7 (the only pusher) | the words as 4a g2's deferred record | – |
| C9 | `func_8080044C_chfreezy` (C8) | r the ice marker's kind (+0x24), the frozen actor's rotation; w the ice's rotation, position | `model_centre(frozen)`; C10 | none | – | none | `snap` 0 or 1 [O1] | – | – |
| C10 | `func_808004B8_chfreezy` [D: `int` without a value; no caller reads it] (C9) | r both markers' radius, the ice's `scale`; w `target_pitch`, `scale` (when `snap`) | `markers::radius` twice | none (a float division: a zero radius gives an infinity or a NaN, no stop) | – | none | as C9 | – | – |
| C11 | `func_80800538_chfreezy` (C5) | r/w ids bits 8..0 (the sparkle countdown); r activity bit 12 (`frame_flag`), `timer`, position, `scale` | `View::position`; `pitch_and_yaw_between_points`; `next_float_in(0, 160)` twice; `set_direction_from_angles`; `add`; `EffectsWorld::spawn_twinkle(position, 0x9E5)`; `seconds_to_frames(next_float_in(0.5, 0.8))` | `seconds_to_frames` (bt_core's: never with these bounds) | the countdown | **the countdown's store keeps nine bits** (15 to 24 frames fit) | – | – | – |
| C12 | `func_808006C0_chfreezy` [D: `s32` without a value; K&R parameter] (C5, C6) | – | C13; `mark_for_deletion(ice)` | none | – | none | – | – | – |
| C13 | `sufreezy_entrypoint_2` [D: called without an argument by C12 and U4; the first register is the ice actor] | r link; w the frozen actor's presentation bit 2 (cleared) | `TrackedActor::actor`; `set_collidable(ice, false)`; with a frozen actor: `freeze_animation(false)`, `set_collidable(true)`, `send_message(STAND_TO)`; `TrackedActor::clear` | none | – | none | – | – | – |
| C14 | `sufreezy_entrypoint_3` (C7, U4's spawn) | – | `play_one_shot(actor, none, the freeze sound)` | none | – | none | – | – | – |
| C15 | `sufreezy_entrypoint_4` (C5, C6, U4; 4c g5 `ch/1pfreeze`) | r the block's position, `scale` | `actor_of_marker`; `create_from_script(position, position, scale, pieces, the shatter particles)`; `play_one_shot(none, the shatter sound)`; 4b `spawn_hit_flash(position, scale × 1.4)` | none | – | none | `pieces`: literals 16 and 8 | – | – |
| C16 | `sufreezy_entrypoint_5` (C6, U4: `TOUCHED`) | – | `actor_of_marker`; `set_collidable(ice, false)`; 4c `is_egg(toucher)`; when it is: `send_to_marker(toucher, FINISH)` | none | – | none | the toucher: the message's marker (G7 for none) | – | – |
| C17 | `sufreezy_entrypoint_6` (C6, U4: `STRUCK`) | w `timer` | `actor_of_marker`; `next_float_in(6, 10)` | none | – | none | the second argument (the striker) is never read | – | – |
| C18 | `sufreezy_entrypoint_7` [D: `int` without a value; `func_80106790` called without an argument takes the first register, the ice marker] (C6, U4: `SHOT`) | r link; w frozen presentation bit 2 | `actor_of_marker`; `TrackedActor::actor`; `set_collidable(ice, false)`; `set_collidable(frozen, true)`; `freeze_animation(false)`; `send_message(STAND_TO)`; U1 `match_hit(ice, frozen)`; `HitMatch::is_cell`: 4a `dispatch_hit(frozen, ice, hit)`, else `dispatch_contact(frozen, ice, SHOT)`; `TrackedActor::clear` | none | – | none | the second argument (the shooter) is never read; no frozen actor: G6 | – | – |

**Exceptions.** O6: none (no output pointers). O7: C18 stores in the
original's order (the ice off, the frozen actor on, its animation, the
bit, the message), which differs from C13's (the bit before the
animation): each keeps its own order.

**[D] forms.** C1's entry 1, C13 and C18's actor lookup take their
argument from a register the call does not set; the assembly shows it
holds the caller's first argument (the ice actor, or the ice marker), so
the port passes it. C10, C12 and C18 return nothing (no reader).

**G rows.**

- **G6.** C18 without a frozen actor (the link's marker no longer has
  it): the original sets the collidable bit through a null actor. Panic
  "freeze: a shot ice without its frozen actor" (DEVIATIONS row; glitch
  candidate: a shot that reaches the ice in the frame between the frozen
  actor's removal and the ice's update). C4 the same: "freeze: restoring
  the classes of a frozen actor that is gone".
- **G7.** C16 with a message argument that is no marker: 4c's `is_egg`
  reads through it. Panic "freeze: touched by no marker" (DEVIATIONS row;
  glitch candidate: whether a touch without a marker reaches an ice is
  not known).
- **G8.** C9 and C10 test the ice marker's kind against the block's
  literal; both ice kinds' descriptors give that kind, so the chunk ice
  (U4) also takes the frozen actor's rotation, moves to its model centre
  and gets the size ratio in `target_pitch`, which U4 uses as its age
  (the touch's gate). Defined behaviour, reproduced.
- **G9.** C8 keeps the frozen actor's target classes in four bits; a
  mask with classes 4 to 6 loses them when the ice restores it.
  Reproduced (the wrap row of C8).

## 3. State (ids T)

No variable. The overlays' initialised data is ROM content: the three
sound scripts (freeze, shatter, resisted) and the shatter's particle
script, held as references (O14) in `Combat::freeze` (S-L9-1, the
demand of Q-4dL9-2 grows by this field), loaded by `bt_game`'s loader;
the descriptor's data is the registry's (K2: `KindData`). Per actor: the
ice block's data block 1 (`TrackedActor`), the actor fields of §8.

## 4. Types (ids T)

```rust
/// T13 [fixed]. ROM references of the freeze (U3 and U4), `Combat::freeze`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FreezeData {
    /// `su/freezy`: the sound when an actor freezes (C14).
    pub freeze_sound: SoundScriptRef,
    /// `su/freezy`: the shatter's sound and particles (C15).
    pub shatter_sound: SoundScriptRef,
    pub shatter_particles: ParticleScriptRef,
    /// `ch/freezy`: the sound when an actor resists the freeze (C7).
    pub resisted_sound: SoundScriptRef,
    /// U4's three values of `ch/newfreezy`'s data (T16).
    pub chunk_ice: ChunkIceData,
}

/// T14 [fixed]. The ice block's data block 1: 4a g3's link record (R-block).
/// `impl KindState for TrackedActor {}` is a demand on 4a g3 (Q-4dL9-12).
pub type IceLink = TrackedActor;

/// The world the freeze needs.
pub trait FreezeEnv: ActorWorld + CombatState + CombatWorld + EffectsWorld + DeferredWorld
    + SoundWorld + EngineWorld + ModelWorld + AbilitiesWorld + PhysicsWorld + HandlerWorld + PlayerWorld {}

/// The ice block's actor id and the marker kind C9 tests (literals of the code).
pub const ICE_BLOCK: ActorId = ActorId(0x363);
pub const ICE_MARKER_KIND: i32 = 0x2F6;
/// C11's sprite.
pub const SPARKLE_SPRITE: i32 = 0x9E5;
```

Catalogue: `FreezeData`, `IceLink` (alias of 4a's record), `FreezeEnv`.

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `chfreezy_entrypoint_0` + `D_80800700` | `block_info<W: FreezeEnv>() -> ActorInfo<W>` and `block_entry<W>() -> KindEntry<W>` | ported (K2) | C2 | fixed |
| F2 | `func_8080000C_chfreezy` | `fn block_first_update<W>(world, ice: ActorIndex)` (private hook) | ported | C3 | fixed |
| F3 | `func_8080003C_chfreezy`, `func_80800068_chnewfreezy` | `restore_target_classes<W>(world, ice: ActorIndex)` | ported, merged (copy: U4's is the same body) | C4 | fixed |
| F4 | `func_80800080_chfreezy` | `fn block_update<W>(world, ice)` (private hook) | ported | C5 | fixed |
| F5 | `func_80800190_chfreezy` | `fn block_on_message<W>(world, ice, message: Message, argument: i32) -> i32` (private hook) | ported | C6 | fixed |
| F6 | `chfreezy_entrypoint_1` | `freeze<W: FreezeEnv>(world, actor: ActorIndex, point: &ShortVec3)` (5b-1's demand; `CombatWorld::freeze` R-up) | ported | C7 | fixed |
| F7 | `chfreezy_entrypoint_2` | `fn encase<W>(world, args: &[u32])` (a `DeferredHook<W>`, private) | ported | C8 | fixed |
| F8 | `func_8080044C_chfreezy` | `fn place_on_frozen<W>(world, ice, frozen: ActorIndex, snap: bool)` | ported | C9 | fixed |
| F9 | `func_808004B8_chfreezy` | `fn fit_to_frozen<W>(world, ice, frozen, snap: bool)` | ported [D] | C10 | fixed |
| F10 | `func_80800538_chfreezy` | `fn sparkle<W>(world, ice)` | ported | C11 | fixed |
| F11 | `func_808006C0_chfreezy` | `fn release_and_remove<W>(world, ice)` | ported [D] | C12 | fixed |
| F12 | `sufreezy_entrypoint_0`, `_1` | `start_thaw_timer<W>(world, ice: ActorIndex)` | ported, merged (duplicate: `_1` only calls `_0`) [D] | C1 | fixed |
| F13 | `sufreezy_entrypoint_2` | `release_frozen<W>(world, ice: ActorIndex)` | ported [D] | C13 | fixed |
| F14 | `sufreezy_entrypoint_3` | `play_freeze_sound<W>(world, actor: ActorIndex)` | ported | C14 | fixed |
| F15 | `sufreezy_entrypoint_4` | `shatter<W>(world, ice: MarkerId, pieces: i32)`; `CombatWorld::shatter_ice_block` calls it | ported | C15 | fixed |
| F16 | `sufreezy_entrypoint_5` | `finish_toucher<W>(world, ice: MarkerId, toucher: Option<MarkerId>)` | ported | C16 | fixed |
| F17 | `sufreezy_entrypoint_6` | `restart_thaw_timer<W>(world, ice: MarkerId)` | ported (the unread second parameter dropped) | C17 | fixed |
| F18 | `sufreezy_entrypoint_7` | `pass_hit_to_frozen<W>(world, ice: MarkerId)` | ported [D] (the unread second parameter dropped) | C18 | fixed |

Counts: 19 originals; 18 items; merged 1 (`_1` into F12; U4's copy into
F3 is counted in U4); split 0; deferred 0; dropped 0.

```rust
/// F6. Freezes an actor at a hit point, unless it is being deleted or is
/// frozen already; an actor that resists loses its resistance instead.
#[doc(alias = "chfreezy_entrypoint_1")]
pub fn freeze<W: FreezeEnv>(world: &mut W, actor: ActorIndex, point: &ShortVec3);
/// F12. The ice's thaw time: 6 to 10 seconds in `timer`.
#[doc(alias = "sufreezy_entrypoint_0")] #[doc(alias = "sufreezy_entrypoint_1")]
pub fn start_thaw_timer<W: FreezeEnv>(world: &mut W, ice: ActorIndex);
/// F13. Lets the frozen actor go: the ice is no longer collidable; the
/// actor (if the link still has it) is unfrozen, animated, collidable and
/// gets `STAND_TO`; the link is cleared.
#[doc(alias = "sufreezy_entrypoint_2")]
pub fn release_frozen<W: FreezeEnv>(world: &mut W, ice: ActorIndex);
/// F15. Particles, the shatter sound and a flash at the ice.
#[doc(alias = "sufreezy_entrypoint_4")]
pub fn shatter<W: FreezeEnv>(world: &mut W, ice: MarkerId, pieces: i32);
/// F18. The shot passes to the frozen actor as a hit of the ice.
#[doc(alias = "sufreezy_entrypoint_7")]
pub fn pass_hit_to_frozen<W: FreezeEnv>(world: &mut W, ice: MarkerId);
```

R-up on `CombatWorld` (U3): `freeze(actor, point: &ShortVec3)` (callers
outside: U1's `apply_hit` calls the free function; 5b-1's walker and
flyer hits through the trait); `shatter_ice_block` exists (F15).

## 6. The cut

`subsystems/combat/freeze/mod.rs`: F3, F6, F12 to F18, `FreezeData`,
`FreezeEnv`, the kinds' list (`freeze_kinds<W>() -> Vec<(ActorId,
KindEntry<W>)>`, both ice kinds, for the core's list of 5-0 §3.8).
`freeze/block.rs`: F1, F2, F4, F5, F7 to F11 (the block kind and the
encasing; F7 lives here because its fallback is the block). U4 adds
`freeze/chunks.rs`. Each function is short; F5 is one `match` over the
four messages, each arm a call sequence of 2 to 4 calls.

## 7. Idioms

- F5 decodes the argument with 4a's `argument_marker` (Q-g3-12 (a)); the
  reply is `i32` as the hook type has it.
- F7's words: `[marker_argument(frozen), snap, x, y, z]`; the hook
  decodes them in that order. The original reads the frozen actor again
  from its marker after the chunk ice's spawn (the array may move); the
  port does the same lookup (one more `actor_of_marker`).
- The link is read with 5-0's `block_mut::<IceLink>(world, ice, 1)`,
  copied out around `TrackedActor::track` and `actor` (R-local's
  exception: a kit record passed `&mut` beside the world) and stored
  back.
- Presentation bit 2 and behaviour bit 24 are read and written through
  the owner's views (Q-4dL9-13), not masks.

## 8. Names (ids N)

| Id | Original | Name |
|---|---|---|
| N16 | actor +0x58 | `timer` (5-0 T25): the **thaw time** |
| N17 | actor +0x50 (`unk50`) in the block | `target_pitch` used as the **target scale** (5-0 §4.1: a kind's own float keeps 4a's name) |
| N18 | presentation bit 2 ("spawned", "active", the byte +0x7B's bit 2) | **frozen**: `PresentationFlags::frozen`, `set_frozen` (R-bit: L9 decides; stage F's "cleared on deletion") |
| N19 | behaviour bit 24 (the byte +0x74's bit 0) | `BehaviourFlags::resists_freeze`, `set_resists_freeze` (P; R-bit; cleared on deletion) |
| N20 | presentation bits 23..20 (`unk79_4`) | the **saved target classes** (Q-4dL9-13) |
| N21 | ids bits 8..0 (`unk6C_0`) in the block | the **sparkle countdown** (Q-4dL9-13) |
| N22 | messages 3, 4, 5 | 5b-1's `STAND_DOWN`, `STAND_TO` (the freeze sends them: frozen, released); `FINISH` (P: 5, what the eggs do on it) |
| N23 | `_1`/`_0`, `_2`, `_3`, `_4`, `_5`, `_6`, `_7` | `start_thaw_timer`, `release_frozen`, `play_freeze_sound`, `shatter`, `finish_toucher`, `restart_thaw_timer`, `pass_hit_to_frozen` |
| N24 | `D_80800300`, `D_80800314`, `D_80800328` (su), `D_80800748` (ch) | `freeze_sound`, `shatter_sound`, `shatter_particles`, `resisted_sound` |
| N25 | "attacker" (entry 7's first parameter) | `ice`: it is the ice's marker (the assembly) |

## 9. For the specification and the adapter

- **State:** the actor array with the ice and the frozen actor
  (position, rotation, scale, `target_pitch`, `timer`, the flag words,
  data block 1 as the link's 8 bytes); markers (kind, radius, target
  classes, collidable bit); the deferred list; the overlays' data as
  `[[rom]]` (`sufreezy`, `chfreezy`).
- **Raw values:** the link's number matching and not; presentation bits
  23..20 any nibble; the countdown 0 to 511; behaviour bit 24 and
  presentation bit 2 set and clear on both actors; lifecycle bit 17 on
  either.
- **Thresholds:** `timer` exactly 1.0 (C11); the countdown 0 and 1; the
  step of the thaw timer through zero (`step_timer`).
- **Stubs:** the thaw's draw (`next_float_in`, one per call: a stub with
  `args = ["f32", "f32"]`, the bounds logged, `value = "random"`),
  `play_one_shot`, `create_from_script`, `spawn_hit_flash`,
  `spawn_twinkle`, `send_message` (logged; `value = "random"`),
  `is_egg` (`random_bool`), `match_hit` (`random`: the hit word, with
  hand-built cases for −1, −2 and a cell), `dispatch_hit`,
  `dispatch_contact`, U4's spawn (`returns = "ptr"`, `object = { type =
  "Actor*", nullable = true }`), `spawn_at_actor` (the same),
  `model_centre` and `View::position` (`{ out = "f32[3]" }`),
  `markers::radius` (`random`); `DeferredCalls::push` logs its words;
  the link and `actor_of_marker` run for real (`allow`).
- **Objects:** the ice and the frozen actor as `Actor*` objects of the
  case (a `ptr` input for the actor, the frozen one reached through the
  link's marker), the ice's data block 1 as a `TrackedActor` layout of
  8 bytes; a toucher marker as a nullable `ptr`.
- **Callbacks:** F7's address is a word that `DeferredCalls::push`
  logs: the adapter passes the original's address of
  `chfreezy_entrypoint_2` (`call.address_of`). F7 itself is a function
  of the spec with its argument words as `"u32[n]"`. F1 returns the
  descriptor's address in the build (`call.address_of`); the hooks in
  it are checked by a unit test as for U1's getters.
- **G cases:** G6 and G7 as `harness::undefined` (null reads); G8 and G9
  are ordinary cases (the port reproduces them).

## 10. Considered and rejected

- **One "ice" kind for both ice actors:** the two kinds differ in state
  (a cube's scale against a chunk list), draw and messages; the mapping
  keeps them in one module, the descriptors stay two.
- **The link as an `ActorIndex` field (the mapping's rust note):** the
  original validates the link by the marker's number every frame
  (`TrackedActor`), which the port keeps (R-block).
- **A `Frozen` component on the victim (the mapping's note):** the frozen
  state is a flag bit of the victim's actor (N18) and the link is the
  ice's; nothing else to own.
- **`shatter` with an `ActorIndex`:** the callers hold the marker (the
  message hooks pass `actor.marker`); the lookup is the original's.
- **F16 named `deflect_egg` (the mapping):** it finishes any egg that
  touched and turns the ice's collision off; it deflects nothing.

The mapping's entries (read in full 2026-11-17), answered: `ch/freezy.c`
"how ch/newfreezy differs" — U4's chunk ice is tried first and the
block (0x363) is the fallback when the frozen kind lists no chunks
(F34 `None`, C8); "ch/1pfreeze may belong here" — it is 4c g5's (the
frozen player) and only calls F15 `shatter`, which takes its marker.
`su/freezy.c`'s rust note (`_1` calls `_0` without an argument, read
the asm): `_1` passes its own argument register on unchanged, so `_0`
gets the ice; F12 merges both (the [D] form of C1).

## 11. Open questions

In `combat.md` §11: Q-4dL9-12 (core kinds: `KindEntry` and the
accessors), Q-4dL9-13 (the actor fields used under other meanings and
the two bits L9 names), Q-4dL9-14 (the `ICE_CHUNKS` reply, U4),
Q-4dL9-15 (`play_one_shot` without a position).

## 12. Checks

- [x] The C of the 19 functions read in full; each once in §5.
- [x] The [D] forms checked in the assembly (the first register through
  entry 1, entry 2's callers, entry 7's lookup).
- [x] Stop points: none of the unit's own (bt_core's `seconds_to_frames`
  bounded).
- [x] Wraps: the four-bit save, the nine-bit countdown.
- [x] Thresholds with specials.
- [x] No table pointers: the scripts as references (O14).
- [x] Closed sets and flags: O1 (`snap`), the two bits through views.
- [x] No duplicate type (grep `FreezeData`, `IceLink`, `TrackedActor`).
- [x] One representation (the link is 4a's record).
- [x] No long function.
- [x] Repeated blocks: F3's copy merged; F11 and U4's release differ.
- [x] Names.
- [x] No initialised data.
- [x] No body or quoted C.
- [x] Ids, rejected forms.
- [x] Questions.
- [x] Declarations compiled: `workers/p4d/l9/src/subsystems/combat/freeze/{mod,block}.rs` (`cargo check` clean, no warnings, against stand-ins in `standins.rs`).
- Not checked: who sets behaviour bit 24 (N19 is named from C7 alone);
  whether a touch without a marker reaches an ice (G7).
