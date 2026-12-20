# Interface plan: wave 5 (5-0), the actor kinds and the level content (decomp `dd255b2`, port snapshot `af49620`)

> **Erratum (2026-12-19, wave 6, Q-6W-13):** K7's form `Vec<(ActorId, KindEntry<W>)>` with the data read from the ROM holds for the lists of wave 5 and 6. The core's lists keep their committed form (`current_kinds` with the data in code, 4d L9): `bt_game`'s registry walk takes both, and its oracle (6-W W5) checks both kinds of descriptor against the original. Messages 1, 2 and 0x97 are global (`Message::POSSESSED`, `RELEASED`, `ATTACH_POINT`; 6-3, Q-63-1, Q-63-3).

> **PROGRESS NOTE (keep current; a resumed run starts here)**
>
> - **State (2026-11-16, first pass, Fable):** complete as a first version;
>   every section is written, the declarations of §3 and §4 compile in
>   `workers/p5/scratch` (`cargo check` clean, one unit test on the blocks'
>   copy and comparison passes). The run went to the end of its scope; what
>   it read thinner than the brief asks is listed here and in §12.
> - **Read in full:** `porter/briefs/interface_5_0.md`,
>   `porter/planner_brief.md`, `wave4/FABLE_PLANNING.md`,
>   `wave4/STAGE_F_RECORD.md`, `wave4/plans/4a/INTERFACE.md`; of
>   `4b/INTERFACE.md` §1 to §3, §5.1, F40, §13; of `4c/INTERFACE.md` §1, §2,
>   §5.1 and the answers; ARCHITECTURE §2, §3 (the crate table), §4.3,
>   §4.12 to §4.14, D-14, D-15, D-27; RULES R-1.10 with a and b, R-4.8;
>   PORTING_GUIDE §8; the snapshot's `kind.rs`, `world.rs`, the `Actor` and
>   its data-block functions (`array.rs`); 4a group 2's `registry.md`; the
>   inputs (survey, both near-copy lists); the mapping's summary of every
>   TU part of wave 5 (479 rows, cut at 210 characters; in full for the
>   shared parts: `su/bgame`, `su/multiscore`, `ch/scorepoints`,
>   `core2/1E837B0`, `core2/1EAB8B0`, `ch/gameselect`, `su/coaster` with
>   `data`, `fly`, `flydata`, `hit`, `su/kickball`, `su/quiz`, `su/jiggy`,
>   `ch/powerhut`, `su/mole`, `ch/mumbo/pad`, `ch/electricfence`).
> - **Read of the C, in full:** `ch/doormake.c`, `ch/lava/slab.c`,
>   `ch/lava/slabswitch.c` (the trial kinds), `ch/mine/lobbydoor.c`,
>   `ch/crashmat.c`, `ch/jellycastle.c`, `ch/doubloon.c`,
>   `ch/bigtopticket.c`, `ch/bigfoot.c`, `ch/lagoon/pirate.c`,
>   `ch/warriorbaddy.c`, `ch/lilterry.c`, `ch/mole/_cuckoo.c`,
>   `ch/witchy/shockpadswitch.c`, `ch/TalTorpWall.c`, `ch/crackarwall.c`,
>   `ch/tnt/hut.c`, `ch/terryteeth.c`; **in part:** `ch/door.c` (lines 1 to
>   330 of 643: the state machine, the poses, the sounds, the start of
>   opening), `ch/swit.c` (lines 160 to 335 of 449: entry points 6 to 10
>   and their helpers), `ch/lava/entrydoor.c` (its two functions),
>   `su/coaster.c` (the type views and the uses of the data blocks);
>   **single functions:** the eight shapes the near-copy list finds in
>   three or more TUs, ten functions of `core2/1EA9160.c` and
>   `core2/1EAAD80.c`, four of `core2/1EAB8B0.c` and `core2/1E837B0.c`.
> - **Not read (the group planners read them):** every other function of
>   the 411 TUs. In particular the second half of `ch/door.c`, twelve of
>   the fifteen entry points of `ch/swit.c`, the bodies of `su/coaster*`,
>   `su/bgame.c`, `su/multiscore.c`, `ch/scorepoints.c`; of the families of
>   §6 the members beyond the two named there. `mapping/types.toml` was not
>   searched for the content's types (none of §4 was found in the crates).
> - **Measured by script** (over the C of the 411 TUs, heuristics): the
>   actor's fields the kinds touch (`fields.py`), what the kinds call and in
>   which module (`calls5.py`), the shared functions inside wave 5, the cut
>   (`groups.py`).
> - **Next:** the author's answers to Q-5-1 to Q-5-11 (Q-5-1 and Q-5-2
>   first: they change committed code and D-27's wording); the oracle trial
>   of §3.9 with the two trial kinds; then the group planners in two rounds
>   (§7.3).
> - **Answers applied (2026-11-18):** the catalog's entries for wave 5
>   (`wave4/QUESTIONS_W4_OPUS.md`; the list is the section "Answers
>   applied (2026-11-18)" at the end): P1-15, P1-17, P2-160, P2-163,
>   P2-167, P2-169 and P1-01 in this plan; the rest in the group plans of
>   5a-1, 5b-1 and 5c-6, or noted for the later rounds. Open: none of the
>   catalog's; Q-5-4 to Q-5-9 as before. The scratch crate is unchanged
>   (the group crates carry the change).
> - **Answers applied (2026-12-12):** wave 5's catalog
>   (`wave5/QUESTIONS_W5.md`), the entries that name this plan: P1-07
>   (§5.2 tannoy), P1-14 (N-10), P1-15 (N-13), P1-16 (N-3), P1-23 and
>   P2-10 (K5), P1-24 and P2-01 (§5.2 collectibles), P2-04 (N-7), P2-05,
>   P2-06, P2-07 (K6), P2-25 and P4-01 (§5.1 rows); the list is the
>   section "Answers applied (2026-12-12)" at the end. The scratch crate
>   follows (`shared.rs`). Open: none of the catalog's.
> - **Scripts in `workers/p5/scratch/`** (reusable; they print names and
>   counts, `c.sh`, `cc.sh`, `code.sh` and `fn.py` print C for reading):
>   `inv.py [family] [cut]` (the wave's TU parts per module, from the
>   mapping), `ent.py <cut> <path…>` (mapping entries), `fields.py` (actor
>   fields the kinds touch), `calls5.py mods | top n | mod <prefix> | w5 |
>   tu <path> | users <regex> | demand n` (callees of wave 5; `demand`
>   writes `out/demand.txt`, 1,136 rows: every callee in the game core with
>   its sub-wave, module, TU count and whether a 4a to 4c plan names it),
>   `dem.py <wave> <n>`, `groups.py [list]` (the cut of §7 with its sums),
>   `twins.sh` (line likeness of TU pairs), `where.sh <callee…>` (the row
>   of the earlier plans that names an original).

## 1. Summary

Wave 5 ports the content: 411 TUs, 479 TU parts, 5,359 functions, about
166,000 lines of C, in 28 groups. This plan fixes what every group needs
before it plans a kind:

- **The kind pattern** (§3): a kind is a module of `bt_game_content` that
  exposes an **entry** (where its descriptor's data lies in the ROM, and a
  function that gives the descriptor with its hooks). Its hooks are free
  functions **generic over the world**, with the service traits of 4a to 4d
  as bounds; `bt_game` instantiates them with its `World` and fills the
  registry (Q-5-2: this refines D-27's "content takes `&mut World`").
- **The kind's own state: Q-4a-3 decided as (b), in a refined form**
  (§3.2): each of the actor's four blocks (the local block at +0x18 and the
  three data blocks at +0x82) holds an owned, typed state behind a trait
  object (`KindBlock`); a kind reaches it in short borrows through
  accessors, never across a call through the world. A library that keeps
  its state inside a host kind's block (the switch, the walker) is generic
  over the host's state (`Embeds<P>`). Compiled with two real kinds, the
  slab door and its switch.
- **How a kind reaches the world** (R-reach of 4b, for the content, §3.5):
  the framework's state and the kit directly; every other module of the
  game core through its service trait; other content through direct calls.
- **Sixteen families of near copies** (§6). Only five are near copies in
  the strict sense (code alike up to literals) and become one parameterised
  module each; the two big libraries (50 door TUs, 41 switch TUs) and the
  shared enemy AI stay a library with one small module per member; the
  "twins" of ARCHITECTURE §4.14 (the kickballs, the food stands, Boggy's
  kids) share a few functions and stay separate modules over shared
  helpers; the original's own tables become typed ROM rows.
- **The cut** (§7): 28 groups of 4,502 to 7,370 lines, re-cut by likeness
  inside the draft's four sub-waves; no interface plans for 5a to 5d, but
  **two planning rounds** (the five groups that own a library first).
- **27 shared types** (§4), the services the kinds use with the method
  each has in the earlier plans (§5.1), and the demand on 4a to 4d that no
  plan names yet (§5.3: about 690 callees, 351 of them in 4d's leaves).
- **The vocabulary** (§8) and eleven open questions (§11).

The shape in one paragraph: the actor holds its kind's state in typed
blocks; a kind's hook gets the world and the actor's index, reads what it
needs into locals, calls kit functions and service methods with the whole
world, and writes back in a short borrow; what the original keeps in an
overlay's variables is a field of one `Content` struct behind one state
trait; what it keeps as initialised data is a typed table loaded from the
ROM into that struct, the descriptor's own data included; libraries are
modules of generic functions that members use as hooks or call from their
own.

## 2. What is fixed before this plan

- **Stage F** (record with §8 to §11) and D-27: actors in a `Vec` with the
  original's swap-remove, `MarkerId` as the stable id, the reverse cursor,
  `ActorInfo<W>` as a `Copy` descriptor of data and `Option<fn>` hooks,
  `KindRef` into the registry of `bt_game`, messages with the three reply
  registers as state.
- **4a** (`plans/4a/INTERFACE.md` with §13 to §15, and the group plans as
  far as they name what kinds call): `ActorWorld`, `Framework`, the flag
  newtypes and R-bit, the component ids, the kit's functions as free
  functions over the world, the pattern of §5.3, R-up, R-lower, R-generic,
  R-kinds, the descriptor's data fields (group 2's T4), `KindRegistry` and
  `ActorWorld::kind_of` (Q-4a-4), `DeferredCalls<W>`, `MarkerHandlers<W>`,
  `DrawHook<W>`, the vocabulary N1 to N33.
- **4b** (`plans/4b/INTERFACE.md` with §13): R-reach (a module boundary is
  a trait boundary), the state-struct and state-trait pattern, R-hook, the
  service traits of its modules, `FrameworkWorld` (F40), `GameFlag`,
  `MapId`, `DrawLayer`.
- **4c** (`plans/4c/INTERFACE.md` with its answers): R-player and
  R-outside (code outside the player reaches it through the service
  traits, a player is its `PlayerSlot`), the thirteen traits,
  `TransformationId`, `InterruptId`, `ControlLock`, `AbilityId`.
- **4d** is planned at the same time. What the kinds call in its modules
  is §5.3's table; this plan names no method of a 4d trait.
- **The author's decisions** F5 (this plan decides Q-4a-3 on paper, with a
  trial at declaration level; the oracle trial comes before the porting)
  and F6 (the groups may be re-cut; this plan decides about 5a to 5d's own
  interface plans).
- **The crates** (D-14, D-15): `bt_game_content` holds the kinds; the
  shared parts of two families are modules of `bt_game_core` that wave 5
  ports: `collectibles` (the registry and the inventory, `core2/1EA9160.c`
  and part of `core2/1EAAD80.c`) and `subsystems::minigame` with
  `sub_game` and `scoreboard` (`core2/1EAB8B0.c`, part of
  `core2/1E837B0.c`, `su/bgame.c`, `su/multiscore.c`). They follow 4b's
  pattern for a core module (a state struct, a state trait, a service
  trait: `CollectiblesWorld`, `MinigameWorld`, the names 4b uses already).

## 3. The kind pattern (ids K…)

Declared and compiled in `workers/p5/scratch/src/` (`local.rs`, `kind.rs`,
`door.rs`, `switch.rs`, `slab.rs`, `registry.rs`; `services.rs` holds
stand-ins of what the trial calls in wave 4).

### 3.1 What the original keeps — the facts

Measured over the 411 TUs (`fields.py`, `calls5.py`; counts of TUs):

| Where a kind keeps state | TUs | What |
|---|---:|---|
| the local block (actor +0x18, 0x20 bytes) | 216 by name, more by cast | scalars, vectors, markers of other actors, handles; cast to a struct per kind |
| the data blocks (the handles at +0x82, reached with `func_80100094`) | 147 (1,775 uses) | a struct per kind or library, sized by the descriptor's two sizes or by a builder; arrays whose length is a placement value (a school of fish); lights, emitters, heap blocks |
| the actor's float at +0x58 | 171 | a timer, counted down by `bt_core::time`'s two step functions (197 of 981 uses) |
| the floats at +0x54 and +0x50 | 108, 62 | the target yaw and pitch, and in about one use in eight an integer of the kind's own (a registry index, a player's transformation) |
| the marker at +0x3C | 76 | another actor the kind belongs to or owns |
| the byte at +0x5F, the word at +0x14 | 32, 30 | the loop sound, the collision filter (4a's fields) |
| variables and initialised data of the overlay | most | tables of scripts and parameters (ROM content), a few variables, a few tables the code writes |

Three facts decide the form:

1. **A block is shared by layers.** The door library keeps its block in
   data block 0 and leaves the local block to the member. The switch
   library keeps three words of the local block and the actor's three
   floats, the member the other words. The walker keeps a header of 0x1C
   bytes at the start of data block 0 and hands the rest of the same block
   to its member, and one word of the local block.
2. **The framework reads a kind's block in a few fixed places** whatever
   the kind: the fade's timed mode (the local block's first two words),
   the shadow kind (its own block), `kit::route`'s anchor and
   `kit::bounce`'s eight floats (4a's group plans: parameters and a kit
   struct).
3. **Blocks hold what bytes cannot:** markers, lights, emitters and
   buffers that the port owns as values (D-20, stage F's A5).

### 3.2 K1 The kind's own state: Q-4a-3 decided — fixed if Q-5-1 is accepted

**Decision: (b), an owned typed state per kind behind a trait object, one
per block.** The actor's `local` (+0x18) and its three `local_data`
(+0x82) each become a `KindBlock`: empty, or a boxed value of a type the
kind (or the library) declares.

```rust
// bt_game_core::actors::framework::local (new file; compiled in scratch/src/local.rs)
pub trait KindStateBase: Any + Debug {          // implemented for every state type
    fn clone_state(&self) -> Box<dyn KindState>;
    fn eq_state(&self, other: &dyn KindState) -> bool;
    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;
}
impl<T: KindState + Clone + PartialEq> KindStateBase for T { /* … */ }

pub trait KindState: KindStateBase {            // a kind writes `impl KindState for Slab {}`
    /// The framework's views of a block whatever its kind (fact 2).
    fn timed_fade(&mut self) -> Option<&mut TimedFade> { None }
    /// P1-15 (4d L4, Q-4dL4-5): the option menu the block holds; `OptionMenu`
    /// and the states that embed or own one override it, and 4d L4 resolves
    /// `OptionMenuAt::Block { owner, block }` through it.
    fn option_menu(&mut self) -> Option<&mut OptionMenu> { None }
}
pub trait Embeds<P>: KindState { fn part(&self) -> &P; fn part_mut(&mut self) -> &mut P; }
impl<P: KindState> Embeds<P> for P { /* itself */ }

#[derive(Debug, Default)]
pub struct KindBlock(Option<Box<dyn KindState>>);   // Clone and PartialEq through KindStateBase
impl KindBlock {
    pub fn is_empty(&self) -> bool;
    pub fn set<T: KindState>(&mut self, state: T);
    pub fn clear(&mut self);
    pub fn get<T: KindState>(&self) -> Option<&T>;
    pub fn get_mut<T: KindState>(&mut self) -> Option<&mut T>;
    pub fn expect<T: KindState>(&self) -> &T;                     // panics: empty or another type
    pub fn expect_mut<T: KindState>(&mut self) -> &mut T;
    pub fn or_default<T: KindState + Default>(&mut self) -> &mut T; // the zeroed block
    pub fn state_mut(&mut self) -> Option<&mut dyn KindState>;      // for the framework's views
}
pub struct RawLocal(pub Vec<u8>);               // a block no code has typed: the bytes as they are
impl KindState for RawLocal {}

// Actor: `pub local: KindBlock` (+0x18) and `pub local_data: [KindBlock; 3]` (+0x82)
```

Rules that go with it (fixed):

- **R-block (which block).** A state lives in the block the original
  keeps it in: the local block or data block 0, 1 or 2. The adapter maps
  block for block. No kind merges two blocks into one state or splits
  one.
- **R-zero.** `Default` of every state type is the original's zeroed
  block; a unit test of the adapter's model says so. The local block's
  state is made on first use (`or_default`: the constructor zeroes the
  block, an empty `KindBlock` is that block). A data block exists from the
  moment the original allocates it: a builder calls `or_default` on it
  (an existing state of the type stays, as the original's resize keeps the
  bytes); a block the constructor allocates from the descriptor's two
  sizes is made by the constructor through `ActorInfo::data_blocks:
  [Option<fn() -> KindBlock>; 2]`, which the kind's descriptor function
  fills (the sizes stay in the descriptor's data as read; the adapter
  derives a block's size from its state's type). Q-5-1 lists this change
  of 4a group 2's constructor.
- **R-local (how a hook reaches its state).** In short borrows through
  the accessors of `bt_game_core::actors::framework`, re-exported by
  `bt_game_content::kind` (P1-17) (`local`, `local_mut`,
  `local_part_mut`, `block`, `block_mut`, `set_block`; §3.6). The
  accessor borrows the world, so the compiler refuses a borrow that is
  alive across a call through the world. A hook never takes the state out
  of the actor and never keeps a copy across a call that can reach the
  same actor (a message to itself, a kit function): the original reads
  the actor's memory at every access, and so does the port. Exception, as
  4a §4.6: a kit state struct that a kit function takes by `&mut` beside
  the world is copied out, passed and stored back, around that one call.
- **R-motion (P2-160, 2026-11-18).** The move steps of
  `subsystems::physics` (4b-2) read and write the speed, the velocity and
  `vertical` of the local block of the actor they move, whatever its kind
  (`step_path` runs one for a following actor). A kind that snaps to the
  floor keeps `Motion` as its local block. The adapter checks it: around
  `step_path`'s move step it reads and writes the local block as `Motion`
  (Q-4b2-25 (a)). `move_actor` takes the block copied out and stores it
  back (P2-158): a kind's handler of message 0x4D, which the fall test
  sends meanwhile, does not write the block.
- **R-embed (a library's state inside a host's block).** The library
  declares its part as a plain struct (`Switch`, `Walker`). A host kind
  with state of its own declares a struct that holds the part as a field
  and implements `Embeds<Part>`; a host without own state uses the part
  itself. The library's functions and hooks are generic over the host's
  state: `switch::update::<W, SlabSwitch>`. Where the library's part is a
  header and the member's data follows in the same block (the walker),
  the same trait serves.
- **R-view (the framework's views).** Where the framework reads a block
  whatever its kind, `KindState` gets a provided method that answers
  `None`, and the states that take part override it (`timed_fade`). 4a
  group 1's three views become: the shadow's block a typed state of the
  shadow kind, the fade's timed mode `timed_fade`, the expression block a
  typed state in its data block. A new view is added only with a question
  against this plan.
- **R-raw.** A block that no ported code has typed holds `RawLocal`: the
  framework's own tests, the snapshot of a map's actors (which copies
  blocks through `Clone`), stage F's three data-block functions
  (`func_80100074`, `func_80100094`, `func_801000D8`), which stay as the
  entry points for raw blocks.
- **R-other (another actor's state).** A kind that reads the block of an
  actor of another kind (a boss its part, a part its boss, through the
  marker at +0x3C) names that kind's state type: `block::<W, T>` panics
  when the block holds another type, where the original would read
  foreign bytes. The two kinds are of one family and share the type's
  module.

**The actor's own fields that kinds use (L1, fact table):**

| Offset | Field | Type | Named by | Rule for the kinds |
|---|---|---|---|---|
| +0x58 | `timer` | `f32` | this plan (4a: "first toucher"; 171 TUs) | the kind's general timer in seconds; stepped with `FrameTime::step_timer` and `step_timer_or_expire` (`func_800D9078`, `func_800D90A4`, ported) |
| +0x50, +0x54 | `target_pitch`, `target_yaw` | `f32` (4a group 1) | 4a | a kind that keeps a float of its own there uses the field under 4a's name and says so in its plan; a kind that keeps an **integer** there (about 100 uses) reads and writes it through two helpers of `kind`, `word_of(f32) -> i32` and `float_of_word(i32) -> f32` (the bits as they are, O3), wrapped in a view the kind names by meaning (`registry_index(actor)`); Q-5-4 |
| +0x3C | 4a group 2 `partner`, group 3 `target` | `Option<MarkerId>` | 4a's collected questions | 76 TUs of wave 5 use it for "the other actor of the pair or the set"; this plan recommends `partner` (Q-5-5) |
| +0x5F, +0x14, +0x5C | the loop sound, the collision filter, the health | 4a, 4d | – | used under their owners' names |

Why (b), and what speaks against the others:

- **(a) raw bytes with typed views** cannot hold fact 3: a marker, a light
  or a buffer in a block needs an encoding of references that the adapter
  must know per kind, so the adapter gains nothing; every one of about 400
  kinds writes a byte codec in production code in the console's byte
  order; R-4.8 asks for typed structures, not offsets, in game code.
- **(c) a side table by marker** needs the framework to tell the content
  when an actor is constructed (to reset the state of a reused marker),
  removed and saved in the snapshot, cannot serve the framework's views,
  and has no home in a world the core defines.
- **(b) as 4a states it** ("`Actor` then cannot derive `Clone` and
  `PartialEq`") holds no longer: with `KindStateBase` implemented for
  every state type, `KindBlock` is `Clone`, `PartialEq`, `Debug` and
  `Default`, and `Actor` keeps its derives (compiled; a unit test copies
  and compares two blocks).
- **One state per actor instead of one per block** would need every
  library to find its part in a type it does not know; the blocks keep
  the original's layering, and the adapters map block for block.

Cost (Q-5-1): `Actor::local` (4a group 2's `[u8; 0x20]`) and
`Actor::local_data` (stage F's `[Option<Vec<u8>>; 3]`, committed) change
their type; stage F's three data-block functions are re-signed over
`RawLocal`; the adapter's `model` maps a block's bytes to `RawLocal` and
back; 4a group 1's three views and group 2's constructor follow R-view and
R-zero.

### 3.3 K2 What a kind module is — fixed

- **Module.** One module of `bt_game_content` per kind, or per set of
  kinds that the mapping gives one target (a TU often holds several
  kinds: each kind is a descriptor of its own in that module). The path
  is the mapping's target without `bt_game::`
  (`interactables::slab_door`).
- **What it exposes** (compiled: `slab.rs`):

```rust
/// The kind's entry for the registry.
pub fn door_entry<W: SlabDoorWorld>() -> KindEntry<W>;
/// The descriptor with the kind's hooks (alias: the overlay's getter).
#[doc(alias = "chlavaslab_entrypoint_0")]
pub fn door_info<W: SlabDoorWorld>() -> ActorInfo<W>;
```

  and, private, one function per hook the kind implements itself, with the
  original function's alias. A hook of a library is named in the
  descriptor directly (`update: Some(door::update::<W>)`). In a module of
  several kinds the items carry the kind's name as a prefix.
- **T3 `KindEntry<W> { data: KindDataRef, info: fn() -> ActorInfo<W> }`**
  (`Copy`). `T2 KindDataRef { overlay: OverlayRef, offset: u32 }` says
  where the descriptor lies in the ROM; offsets describe the ROM and are
  code (PORTING_GUIDE §8). The descriptor's data (the ids, the model, the
  flag words, the radii: 4a group 2's fields) is ROM content: `bt_game`'s
  loader reads it as `KindData` and fills the descriptor (§3.8). This
  answers 4a's Q-g1-9 with its option (a).
- **Hooks are code.** Which function sits in which slot of a descriptor
  is taken from the C that defines the descriptor (4b's R-hook: the table
  is not copied, the association is the code's). The **standard hooks**
  that most descriptors name are values of the core:

| Slot | Standard value (TUs of wave 5 that name it) | In Rust |
|---|---|---|
| spawn (+0x38) | `func_80107C2C` (380) | 4a group 2's `construct_from_argument::<W>` |
| draw (+0x14) | `func_80101870` (283), `func_801018A4` (64), `func_8010A730` (45: draws nothing) | 4a group 1's and 3's draw functions as `DrawHook<W>` |
| alternative update (+0x10) | `func_80105834` (337) | the method of `PathWorld` that 4a group 1 names, as a hook value (`<W as PathWorld>::…`); if its signature is not a hook's, a wrapper in `kind` (demand, §5.3) |
| the handlers' getter (+0x2C) | `func_80108ED0` (178) | `subsystems::combat`'s standard handlers (4d; Q-5-6 for the kinds' own tables) |
| any | `func_80102EC0` (71: empty) | 4a group 1's empty hook |

- **Names of the hooks** follow the descriptor's fields: `update`,
  `alternative_update`, `draw`, `first_update`, `on_remove`, `spawn`,
  `on_message`. (The decompilation's comments call the first update
  "init"; N19 and stage F's names hold.)
- **The state number.** A kind's state machine runs on the actor's state
  number (territory bits 15..10, 4a's `kind_state`), which is the index of
  the playing entry of the kind's animation table: `start_animation` and
  `play_animation` set it (`func_80101FDC`, 163 TUs; `func_80102424`,
  140). A kind names its states as constants of 4a group 1's
  `AnimationIndex` in its module (`const OPENING: AnimationIndex`), O2:
  the field stores what it gets and other code reads it; a `match` on it
  has a last arm that does what the original's `switch` does without a
  case (nothing). No kind keeps a second copy of the state number in its
  own state.

### 3.4 K3 Hooks are generic over the world — fixed if Q-5-2 is accepted

A hook is `fn name<W: Bundle>(world: &mut W, actor: ActorIndex, …)`, where
`Bundle` is the kind's **bound bundle**: a trait without methods that
names the traits the kind's functions reach, with a blanket
implementation (4a group 1's `ShadowWorld` is the precedent):

```rust
pub trait SlabSwitchWorld: SwitchWorld + PodWorld {}
impl<W: SwitchWorld + PodWorld> SlabSwitchWorld for W {}
```

- A member's bundle names its library's bundle (`DoorWorld`), so a
  library's hook can stand in the member's descriptor.
- One bundle per module is the rule; a module whose kinds reach very
  different things may give each kind its own.
- The game's `World` implements every service trait, so it satisfies
  every bundle; an oracle adapter implements the traits of one bundle.
- **Why generic, against D-27's "content takes `&mut World`":** the
  oracle compares a kind's hook with stubs at every call that leaves the
  content (R-7.4). With a concrete `World` the candidate would run the
  whole core behind each call, and the stubs' values (what a progress
  flag answers, which actor a spawn returns) could not be drawn by the
  specification. The framework's own kinds (4a's shadow) are generic for
  the same reason. The concrete `World` then holds the content's state as
  well and lives in `bt_game` (Q-5-2).

### 3.5 K4 R-reach for the content: how a kind reaches the rest — fixed if Q-5-3 is accepted

| The callee is | Reached by | Oracle |
|---|---|---|
| the actor's fields, the flag views, methods of `Actor`, of a pool, of `Framework` | directly (`world.actors()`, `world.actors_mut()`) | state of the case |
| the framework's functions whose only bound is `ActorWorld` (the messages, the array, the markers' readers, `mark_for_deletion`) | directly | run for real; a message's target kind is a callback stub, as in stage F's tests |
| **the kit and the actor's body** (`kit::*`, `expression`, `eye_blink`, the animation, rotation, fade, floor and player-sense functions of 4a) | directly, as free functions over the world (4a §5.2); their bounds enter the kind's bundle | run for real under `allow`; what they call in other modules is the stub |
| the framework's functions that construct, spawn or remove actors, acquire or release resources, change the model or run the frame (`spawn*`, `construct_actor`, `set_model`, `acquire_resources`, `model_of`, …) | `FrameworkWorld` (4b's F40; R-up adds the methods) | a stub; a spawn's stub hands out the new actor as an object |
| every other module of the game core (4b, 4c, 4d), also `collectibles` and `subsystems::minigame` | its service trait | a stub |
| `bt_game::session` and its leaves (the replay, the multiplayer set-up) | `SessionWorld` | a stub |
| a lower crate | R-lower of 4a (direct for `bt_core`; the service traits `SoundWorld`, `MusicWorld`, `ParticleWorld`, `LightingWorld`, `ModelWorld`, `ModelRenderWorld`, `SpriteWorld`, `GfxWorld`, `ViewWorld`; `EngineWorld` for their state) | as 4a |
| a library or another module of the content | directly | run for real under `allow`; the member's adapter uses the library's model of its state |
| another kind's hook | the descriptor (`actor_info`) or a message, never a call by name | a callback stub |

- **R-up** holds as in 4a to 4c: a method the earlier plans do not have
  is added to the callee module's trait by the group that first needs it,
  after a grep of this plan, the earlier plans and the other groups'
  plans for the original's name; in a module of 4d the method is listed
  as demand (§5.3) and 4d's interface plan or its group names it.
- **A kit function that takes a state struct** gets it as 4a §4.6 says;
  the kind keeps the struct as a field of its state.
- **Content calls content directly** because the callee is ported before
  or with its user (§7.3) and is small; the exceptions are the two core
  modules of D-15, which are service traits like every core module.

#### Amendment (2026-12-20): the narrow services trait

The author's answer to the porter's questions after K0b (K0b report, point
8; D-W5-41, D-W5-45, D-W5-46). It holds where it differs from the table
and the bullets above. The table's "Reached by" column still decides what
a kind calls directly; what changes is the trait through which it reaches
the rest.

- **The bound of a kind or a family is a narrow services trait**,
  `<Family>Services: ActorWorld` (plus `ContentWorld` or an existing
  services trait where the family needs one), and a bundle
  `<Family>World: <Family>Services` with a blanket impl; the hooks are
  `W: <Family>World`. Precedents: `PickupsServices`, `BreakServices`,
  `FireTorchServices`. It replaces the bundle of wave-4 traits (rows 4 to 7
  of the table: the framework's construct, spawn, resource and model
  functions, the other core modules, the session, the lower crates'
  service traits).
- **One method per callee that leaves the content** and is not reached
  directly. A method takes the name and the signature of the port item it
  stands for; it takes a distinct name only where the same name would be
  ambiguous inside the bound. Its doc names the original function and
  the port item (its path). An existing services trait is used, not
  declared again (REVIEW_CRITERIA §4.1).
- **The kit and the body run for real** (row 3) where their bounds lie
  inside `ActorWorld` and the family's services trait. A kit function
  whose bounds reach a wide trait (`SoundWorld`, `CameraWorld`, ...) is a
  services method like any other callee; its doc names the kit function.
- **The group plans' bundles of wave-4 traits** are the list of what the
  kinds reach: the porter turns the methods the kinds call into the
  services trait's methods. The rest of a group plan holds as written.
- **The oracle adapter implements the services trait** and the state the
  case needs; no case world on the manager adapter's world.
- **No World forwarding in wave 5.** The content owners are not in
  `[owners] forwarded` of `bt_game`'s forwarding configuration: their
  methods stay generated `not_ported!` stand-ins until 6-W's W3b to W3e,
  which write the rows from the methods' docs. A wave-5 unit runs the
  generator and its `--check` when it changes a trait the World
  implements, and writes no row.
- **The kit's direct calls stay** (D-W5-45): the free functions
  `model_of`, `cached_model_of`, `acquire_resources` and
  `release_resources` are called directly inside 4a's framework and kit.
  A branch that reaches them and cannot run in the oracle is pinned in the
  specification, covered by a unit test and listed in the report as a
  coverage gap.
- **DLL trampolines** (`_<name>Dll_entrypoint_<n>`, a `syscall` until the
  game's loader patches it) are loader stubs like any other: the runner
  leads them to the DLL's function when the specification names the DLL
  in `overlays` (runner I14, I20; test I30). A specification stubs the
  trampoline only where the DLL's function needs state the case does not
  hold, as K0b did (D-W5-46).

### 3.6 K5 The pattern of a hook — fixed (compiled: `door.rs`, `slab.rs`)

1. **Read into locals** in one block: `let (yaw, scale) = { let actor =
   world.actors().get(actor); (actor.rotation.y, actor.scale) };` and the
   same for the kind's state: `let (flag, options) = { let door =
   block::<W, Door>(world, actor, 0); (door.flag, door.options) };`
2. **Call** kit functions, library functions and service methods with the
   whole world; nothing borrowed from it is alive.
3. **Write back** in a short borrow: `local_mut::<W, Slab>(world,
   actor).timer = …;` or several fields in one block that ends before the
   next call.
4. **After a send, a spawn or a hook** the actor is looked up again by its
   index (decision A2); the index stays valid through a hook (appends do
   not move it, removal is deferred).
5. **Stores before a stop point** keep the original's order (4a §5.3
   point 7; O6, O9): where the original stores into the block and then
   converts a float, step 3 comes before the conversion, and the unit
   plan names the place.
6. **A library's hook** reaches the library's part through the host's
   state: `local_part_mut::<W, S, Switch>(world, actor)`.
7. **The actor's timer** is stepped in place: the frame time is read
   from `EngineWorld` first, then `FrameTime`'s step function gets
   `&mut world.actors_mut().get_mut(actor).timer` (the step writes the
   field before it answers, as the original).
8. **A `void` hook that ends in a library call** whose reply the
   framework reads returns the callee's reply, checked against the
   assembly at port time (P1-23; P2-01's rule for missing returns). A
   descriptor may name the library's hook directly when the member's hook
   only forwards (5d-4's temple door and `door::on_message`).
9. **K&R calls** ([D], P2-10): the porter reads the assembly in
   `oracle_build/us`; float bits passed in integer registers become the
   `f32` they encode; an extra argument the callee does not declare is
   dropped.

The accessors (`bt_game_core::actors::framework`, beside `KindBlock`, so
that the core's kinds use them too; `bt_game_content::kind` re-exports
them: P1-17; fixed names):

```rust
pub fn local<W, T: KindState>(world: &W, actor: ActorIndex) -> &T;
pub fn local_mut<W, T: KindState + Default>(world: &mut W, actor: ActorIndex) -> &mut T;
pub fn local_part_mut<W, S: Embeds<P> + Default, P>(world: &mut W, actor: ActorIndex) -> &mut P;
pub fn block<W, T: KindState>(world: &W, actor: ActorIndex, slot: usize) -> &T;
pub fn block_mut<W, T: KindState>(world: &mut W, actor: ActorIndex, slot: usize) -> &mut T;
pub fn set_block<W, T: KindState>(world: &mut W, actor: ActorIndex, slot: usize, state: T);
```

(`W: ActorWorld`; in the scratch crate a stand-in trait gives the two
fields the snapshot's `Actor` has not got.)

### 3.7 K6 The content's globals and its ROM tables — fixed

- **T4 `Content`**: one struct of `bt_game_content` for everything the
  overlays of wave 5 keep outside actors, with one public field per
  family (`interactables`, `enemies`, `bosses`, `npc`, `collectibles`,
  `minigames`, `environments`), each a struct with one public field per
  module that has variables or ROM tables. `Default` is the state at
  start-up. **One state trait**, `ContentWorld { fn content(&self) ->
  &Content; fn content_mut(&mut self) -> &mut Content; }`: an adapter
  builds `Content::default()` and fills its module's field.
- **Variables** of an overlay (its `.bss`, the variables of its data that
  the code writes) are fields of the module's struct, named by meaning
  (R-4.1). A variable that the code writes and that starts with a value
  from the ROM is state whose initial value the loader sets (R-1.10's
  last sentence).
- **Initialised data** (scripts of sounds and particles, parameter
  tables, dialog tables, the per-variant tables) is ROM content: one
  struct `<Module>Data` of typed tables per module, a field of the
  module's struct, loaded by `bt_game`'s loader at start-up (4a group 2's
  `RespawnData` is the precedent). A kind passes a table's row or a
  typed reference (O14), never a value.
- **Literals of the code** (a flag's number in a call, an actor id in a
  send, a distance, a duration) are code: named constants in the module
  that uses them, or in the id space's home (§4.3).
- **A module whose state holds a hook** follows 4a's R-generic (its own
  state trait with `Self` as the parameter); none is known yet.
- **`Framework::honey_drops`** (stage F's Q-F9) moves to
  `Content::collectibles` with the honey kind, with an up-call from the
  framework's `free`: group 5a-5.
- **Written data outside an actor block** (P2-05): `.bss` the code writes
  and the core block's unowned parts are content state by this rule
  (zeroed at load, or loaded from ROM where the data starts with a
  value).
- **Fields nobody reads or writes** (P2-06): block fields stay (the
  oracle compares the block's image; the adapter decides what is
  compared, O10); a `.bss` point that is never written becomes a zero
  constant with the symbol as its `doc(alias)`.
- **ROM tables whose reads cross the decomp's symbols** (P2-07): the
  table is extracted from the address range the code reads, typed by its
  rows, with a module-doc note; the decomp's symbols are aliases only.

### 3.8 K7 Registration — fixed (the form), Q-5-7 (the rows)

`bt_game` builds the table of descriptors behind `KindRef` and fills 4a
group 2's `KindRegistry` (compiled: `registry.rs`):

- Each family module of the content exposes one function that lists its
  kinds: `pub fn interactable_kinds<W: InteractablesWorld>() ->
  Vec<(ActorId, KindEntry<W>)>`, where the bundle is the union of the
  family's bundles. The pair's actor id is the row of the original's
  table of getters (`ge/markersDll.c`) the kind stands in.
- `bt_game` walks the lists in a fixed order (R-4.10: the order decides
  `KindRef`'s numbers, which no game code may depend on), reads each
  entry's `KindData` from the ROM, fills the descriptor and registers it.
- The comparison of `gemarkersDll_entrypoint_0` with the filled registry
  (4a group 2's `registry.md` §9) is a unit of `bt_game`, done when the
  last group is ported; until then the registry's test names the ported
  kinds.
- A kind that 4a to 4d port in the core (the shadow, the eggs, the
  player's passengers) is registered by the same walk, from a list the
  core exposes.
  P1-17 (2026-11-18): so are 4d's core kinds (the furnace, the ice kinds,
  the currents, the gas fog, L4's two kinds): the core exposes a list
  function per group of them (for example `freeze_kinds<W>()`) with
  `KindEntry` from `bt_game_core::actors::framework`; until then 4d L6's
  world methods stand in.

### 3.9 The trial, and what the oracle trial must show (F5)

**The trial at declaration level** (done, compiled): the slab door
(`ch/lava/slab.c`: a member of the door family whose first update calls
the builder and two setters, and whose update and message hook are the
library's) and the slab switch (`ch/lava/slabswitch.c`: a member of the
switch family with a message hook of its own that sends to the door's
actor id and starts a camera shot). Declared: the door's block in data
block 0, the switch's part embedded in the member's local-block state,
both descriptors with library hooks, the bundles, the entries, the
registry's walk; with bodies only where the borrow structure shows
(`door::make_sliding`, `door::flag_reached`, `door::update`,
`slab::door_first_update`, `slab::switch_on_message`, `switch::bind_flag`).

**The oracle trial, before any porting of wave 5** (one unit, "K0": the
blocks in the framework, `kind`, the registry's walk, the door library's
functions the slab uses, the two kinds), must show:

1. **A typed block maps to the original's bytes and back**: the adapter
   of `Door` and of `SlabSwitch` reads and writes the 0x48-byte data
   block and the local block; bytes no field names pass through the
   adapter unchanged; `Default` maps to zeros (R-zero).
2. **The harness can give a case a data block**: the handle at +0x82 and
   the block behind it as an object of the case, for `func_80100094` run
   for real (stage F's C3 compared the three functions; whether a kind's
   case can carry a filled block is not known).
3. **A builder on an existing block and on a missing one** behaves as the
   original's resize (R-zero's second half).
4. **The real update loop runs the two real kinds** (stage F's "second
   call-order test"): the getter at actor +0x10 is the kind's real
   getter, the port's registry answers with the same kind.
5. **A message from the switch reaches the door through the registry**
   and the door's hook reads its block (R-local under re-entry: the
   switch holds no borrow while the door runs).
6. **The descriptor's data comes from the ROM**: `KindData` read by the
   loader equals the descriptor the original's getter hands out; the
   constructor makes an actor from it.
7. **A block travels**: a swap-remove of an actor with a typed block and
   a copy of the actors (the snapshot's path) keep it (`Clone`,
   `PartialEq`).
8. **The costs**: lines of adapter per state type, and the time of the
   two kinds' oracle tests, as numbers for the planning of the groups.

If point 1 or 2 fails, the fallback is (a) for the data blocks only
(`RawLocal` with views) and (b) for the local block; the kinds' modules
and signatures stay.

## 4. Types (ids T…)

Declared in `workers/p5/scratch/src/{local,kind,shared}.rs`; compiled.
"Owner" is the group whose unit declares and ports the item; the others
use it and may not declare a second one.

### 4.1 The table — fixed (names, homes, owners)

| Id | Type | Home | Owner | Users | Rule |
|---|---|---|---|---|---|
| T1 | `KindState`, `KindStateBase`, `KindBlock`, `Embeds<P>`, `RawLocal`, `TimedFade` | `bt_game_core::actors::framework::local` | unit K0 (§3.9) | all | §3.2 |
| T2 | `KindDataRef`, `KindData` | `bt_game_core::actors::framework`, re-exported by `bt_game_content::kind` (P1-17); `KindData` beside 4a group 2's `ActorInfo` | K0 | all, `bt_game` | O14, R-4.8 |
| T3 | `KindEntry<W>` | `bt_game_core::actors::framework`, re-exported by `bt_game_content::kind` (P1-17) | K0 | all, `bt_game` | §3.3 |
| T4 | `Content`, `ContentWorld` and the seven family structs | `bt_game_content::state` | K0; each group adds its modules' fields | all | §3.7 |
| T5 | `Door`, `DoorOptions(u32)`, `DoorMotion(u8)`, `DoorStart`, `DoorData`, `DoorWorld` | `interactables::door` | 5a-1 | 5a-2, 5a-3, 5a-4, 5b-5 to 5b-8, 5c-5, 5c-8, 5c-10, 5d-1 to 5d-4 (50 TUs) | the block is data block 0; `DoorMotion` and `DoorOptions` O2, O1; the two poses share bytes between the motions (O3: views) |
| T6 | `Switch`, `SwitchWorld` | `interactables::switch` | 5a-2 | 5a-1, 5a-3, 5a-4, 5b-3, 5c-5, 5c-10, 5d-1 to 5d-4 (41 TUs) | a part of the local block (words 5 to 7) and the actor's `target_pitch` (the presser's transformation, an integer: Q-5-4), `target_yaw` and `timer` (two timers); R-embed |
| T7 | `actor_ids` (constants of 4a's `ActorId`) | `bt_game_content::actor_ids` | every group adds its ids | all | §4.3 |
| T8 | game-flag constants | beside `GameFlag` in `subsystems::progress` (4b) | every group adds its flags | all, wave 4 | §4.3 |
| T9 | `MumboPad(u8)` | `interactables::mumbo_pad` | 5a-2 | 5c-2, 5c-4, 5d-1, 5d-2, 5d-4 | O2; the pad's rows are ROM content |
| T10 | `CollectibleCategory(u32)` | `bt_game_core::collectibles` | 5a-5 | all | O2 |
| T11 | `CollectibleRef { index, category }` | as T10 | 5a-5 | all | the original passes the two as a pair everywhere |
| T12 | `ItemId(i32)` | as T10 | 5a-5 | all, 4b's `ui` | O2 |
| T13 | `CollectiblesWorld`, `Collectibles` (state), `CollectiblesState` | as T10 | 5a-5 | all, 4a, 4b | 4b's module pattern; the inventory's counts are stored masked with code bytes of the original (ARCHITECTURE §4.9): the plain value is the state, the adapter applies the mask (O10) |
| T14 | `RecordId(i32)` | `bt_game_core::subsystems::minigame` | 5c-6 | 5c-7 to 5c-11 | O2 |
| T15 | `RecordOrder(i32)` | as T14 | 5c-6 | as T14 | O2: the function has a path for other values |
| T16 | `SubGame` | `subsystems::minigame::sub_game` | 5c-6 | 5c-9, 5c-10 and eleven TUs of 5a-4, 5b-5, 5b-7, 5c-1, 5c-3, 5c-5, 5d-2, 5d-3 | a plain struct the controller keeps in its state and hands to the shell (4a §4.6) |
| T17 | `Scoreboard`, `ScoreCard` | `subsystems::minigame::scoreboard` | 5c-6 | 5c-7 to 5c-11 | state of `subsystems::minigame`; the original's sort is stable and stays so (R-4.10) |
| T18 | `Tournament` | `subsystems::minigame` | 5c-6 | 5c-7 to 5c-11, `session::game_select` | – |
| T19 | `MinigameWorld`, `Minigames` (state), `MinigameState` | as T14 | 5c-6 | as T16 and T17 | 4b's module pattern |
| T20 | `RoundOutcome`, `RoundLine` | `subsystems::minigame` | 5c-6 | 5c-9 (balloon burst, hoop hurry), 5c-10 (Chompa's belly) | one function of 197 tokens that three controllers repeat with other literals: a helper with the literals as parameters (O7: the calls keep their order) |
| T21 | `Walker` | `actors::enemies::ai::walker` | 5b-1 | 5b-4 (2 TUs), 5b-8 (1 TU) | the header of data block 0; R-embed for the member's rest of the block |
| T22 | `WalkerKind(u8)` and the walker's parameter rows | as T21 | 5b-1 | 5b-1 | ROM content in `Content::enemies` |
| T23 | `Flyer` | `actors::enemies::ai::flyer` | 5b-1 | 5b-1 | as T21 |
| T24 | `FlyerKind(u8)` and its rows | as T23 | 5b-1 | 5b-1 | ROM content |
| T25 | `Actor::timer` (+0x58) | 4a's `Actor` | K0 names it (L1) | all | §3.2; 4a's neutral accessor of the word, which a kind wraps in private views (P1-17, P3-19: §E, Q-5c6-7 (a)) |
| T26 | `word_of`, `float_of_word` | `bt_game_content::kind` | K0 | all | O3 (Q-5-4) |
| T27 | `InteractablesWorld`, `EnemiesWorld`, … (the families' bundles) | each family's root module | the family's first group | `bt_game` | §3.8 |

### 4.2 Placeholders and who names them (L1) — fixed

- **`Actor`**: +0x58 `timer` (T25). +0x3C: Q-5-5. Every other byte has an
  owner in 4a's table; a kind that needs a byte under another meaning
  raises a question against 4a's table, it does not name a second view
  (R-field), with the one exception of T26.
- **`ActorInfo`**: `unknown_48` and `unknown_4c` (4a: first toucher). The
  first group of wave 5 that finds a descriptor with a value there names
  the field after its reader in the framework (if no ported code reads
  it, it stays in `KindData` as read and unnamed in `ActorInfo`).
- **`Marker`** +0x2C (4a: first toucher): as `ActorInfo`.
- **A kind's own state has no placeholders.** A word of a block whose
  meaning the code does not give is an open question of the unit (the
  planner brief's §5.6), not a `word_3`. Bytes no code reads are not
  fields (O10); the adapter passes them through.

### 4.3 The id spaces — fixed (one home per space)

Kinds pass literals of id spaces that other modules own. Each literal
becomes a named constant in the space's one home, after a grep for the
value; the name is the decompilation's where its headers have one.

| Space | Type (owner) | Home of the constants | Wave 5's uses (TUs) |
|---|---|---|---|
| messages | `Message` (stage F) | `impl Message` in `messages.rs` (4a's N33) | all |
| actor ids | `ActorId` (4a group 2) | `bt_game_content::actor_ids`, one constant per kind that another kind spawns, sends to or searches for | sends by id 93, spawns 90 |
| game flags | `GameFlag` (4b) | beside the type; names from `gameflags.h` | 240 |
| maps | `MapId` (4b) | beside the type; names from `maps.h` | 72 |
| items | `ItemId` (T12) | `collectibles` | 30 |
| collectible categories | T10 | `collectibles` | 44 |
| transformations, abilities, interrupts, control locks | 4c's types | beside each type | 57, 14, 32, 39 |
| dialog texts, sounds, music tracks, models, animations, camera shots, cutscenes | the type its module has in 4a to 4d; where the earlier plans have none, the literal stays a literal of the kind's code with a comment, and the group lists the space as demand | – | most |

## 5. Functions and services (ids F…)

### 5.1 The services many kinds use — fixed (the trait; the method where an earlier plan has it)

From `calls5.py top`: every callee outside wave 5 that 14 or more TUs
call, by module. "TUs" counts TUs of wave 5. A method in italics is not
in an earlier plan: its trait is fixed by R-up, its name is the owner's
(§5.3).

**The framework and the kit (4a; direct, §3.5)**

| Original | TUs | Rust item (4a) |
|---|---:|---|
| `func_80107C2C` | 380 | the spawn hook's standard value (`construct_from_argument`) |
| `func_80101870`, `func_801018A4`, `func_8010A730`, `func_801015D0` | 283, 64, 45, 78 | the draw hooks' standard values and the pre-draw hook (groups 1 and 3) |
| `func_800FFAB0`, `func_800FFA88` | 168, 55 | `mark_for_deletion` (stage F), by marker (group 2 or 3 names the second) |
| `func_80101FDC`, `func_80102424`, `func_80101DDC`, `func_80101E14`, `func_80101F24`, `func_801022E4`, `func_80101E4C`, `func_80101EE4`, `func_80101CDC` | 163, 140, 94, 93, 58, 38, 31, 21, 16 | group 1's animation functions: `start_animation`, `play_animation`, `is_stopped`, `has_passed`, and the readers of the controller |
| `func_80100094`, `func_80100074` | 147, 17 | become the accessors of §3.6 (`block`, `block_mut`, `set_block` / `or_default`); the aliases stay on stage F's functions for raw blocks |
| `func_80106790` | 130 | `Actors::of_marker` (stage F) |
| `func_8010A570`, `func_8010A590`, `func_8010A5B0` | 101, 54, 14 | `set_collidable` (group 3) |
| `func_80101180`, `func_8010114C`, `func_8010108C`, `func_80101074`, `func_80101010` | 93, 31, 24, 23, 19 | `send_to_actor_id`, `send_to_marker`, `send_message`, the reply registers (stage F) |
| `func_80101080` | 58 | `MessageReplies::pointer` (stage F); the kinds read the marker a reply names, mostly the exploder's (Q-F3's `ReplyRef`) |
| `func_80108B04` | 84 | `defer_message` (group 2) |
| `func_80103110`, `func_80102FDC`, `func_80103014`, `func_80103140`, `func_80103DFC`, `func_80103EAC`, `func_80103EF4`, `func_801039E4`, `func_801032B0` | 71, 64, 29, 51, 28, 29, 27, 15, 14 | `Actor::set_active`, `Actor::set_scale`, `sync_marker_rotation`, `set_model` (through `FrameworkWorld`), `model_centre`, and group 1's model metrics |
| `func_80108528`, `func_80108474`, `func_801084B0` | 56, 16, 34 | `spawn_at_point`, `spawn_at_actor` (group 2; through `FrameworkWorld`) |
| `func_80102D78`, `func_80102BF8`, `func_80102CF4`, `func_80102B2C`, `func_80102320`, `func_8010262C` | 39, 34, 23, 22, 15, 14 | group 1's rotation functions (`yaw_towards`, `turn_yaw`, `Actor::facing_target`, …) |
| `func_8010D254`, `func_8010CD28`, `func_8010D5DC`, `func_8010C500`, `func_8010C9B0`, `func_8010CAC0` | 39, 30, 29, 28, 22, 20 | group 3's player sense (`player_sense_position`, the yaw to the player, `PlayerSense::player_within`, …) |
| `func_8010A800`, `func_8010A63C`, `func_8010A624`, `func_8010A3E8`, `func_80109EEC` | 35, 22, 27, 21, 14 | group 3: the draw layer's setter, the prop flag's setters, `Actor::set_collision_scale` |
| `func_80107070` | 22 | `set_respawn_state` (group 2) |
| `_subaddieaudioquick_entrypoint_2`, `_3`, `_4`; `_subaddieaudioloop_entrypoint_4`, `_2`, `_0`, `_7`, `_3` | 158, 59, 41; 83, 31, 15, 15, 14 | `kit::audio`: `play_one_shot` and its siblings, the loop sound (group 1) |
| `_subaddiedialog_entrypoint_11`, `_8`, `_7`, `_9` | 134, 27, 26, 17 | `kit::talk` (group 3): a kind's dialog with its table of lines |
| `_subaddieDll_entrypoint_4`, `_1` | 66, 14 | `kit::util` (group 3; `_4` is `clear_activity_radius(actor, clear)`, P2-25) |
| `_subaddiefade_entrypoint_3`, `_0`, `_1` | 43, 20, 19 | `Actor::start_fade_out_and_delete`, `Actor::alpha`, the alpha's setter (group 1) |
| `_subaddiefind_entrypoint_2` | 41 | `kit::find` (group 3) |
| `_suexpression_entrypoint_7`, `_8`, `_10`, `_12`, `_17`, `_18` | 47, 47, 47, 42, 22, 14 | `expression` (group 1); its block is a typed state in data block 1 (R-view) |
| `_subaddierouteDll_entrypoint_1`, `_3`, `_7`, `_4`, `_5` | 23, 23, 23, 20, 15 | `kit::route` (group 3) |
| `_subaddieskeleton_entrypoint_2`, `_0`; `_subaddiejoy_entrypoint_6`, `_9`; `_subaddiemarker_entrypoint_1`; `_subaddiesect_entrypoint_1`; `_gspropctrl_entrypoint_11` | 23, 19; 16, 15; 16; 16; 28 | `kit::skeleton`, `kit::joy`, `kit::marker`, `kit::sect`, `props` (groups 1 to 3) |

**The game core and the lower crates (service traits)**

| Original | TUs | Trait and method |
|---|---:|---|
| `func_800DA298`, `func_800DA544`, `func_800DA524`, `func_800DA9E4` | 240, 182, 57, 41 | `ProgressWorld::progress_flag`, `set_progress_flag`, the clearing twin, `replace_progress_flag` (4b) |
| `func_800DA3B8`, `func_800DA564`, `func_800DA7A8` | 25, 25, 23 | `ProgressWorld`, *the flag's setter by value and the counters in flags* |
| `func_800C6E38` | 14 | `ProgressWorld`, the ability test with 4c's `AbilityId` |
| `func_800F54E4` | 153 | `PartyWorld::main_player() -> PlayerSlot` (4c) |
| `func_800F64A4`, `func_80090178` | 57, 21 | `PlayerWorld::has_transformation_in` and its main-player form (4c) |
| `func_800F5A00` | 56 | `PlayerWorld::player_position_of` (4c) |
| `func_800F82D4`, `func_80090708`, `func_800F8300`, `func_800F8294`, `func_800F5410`, `func_800F6438` | 39, 25, 21, 21, 20, 28 | `PlayerWorld::set_control_lock`, `set_main_player_control_lock`, `set_control_lock_at`, `place`, `transformation_of`, the "slot in use" test (4c) |
| `func_800F7B9C` | 32 | `StateMachineWorld::send_interrupt` (4c) |
| `func_80105834`, `func_80105A5C`, `func_80105A9C` | 337, 26, 25 | `PathWorld` (the first as a hook's value, §3.3; *the other two*) |
| `func_80108ED0` | 178 | `CombatWorld` (4d names it): the standard handlers' getter |
| `func_800EA05C`, `func_800EA090` | 72, 21 | `ManagerWorld::current_map` (4b), the entrance the map was entered by (4b group 1) |
| `func_800D395C` | 33 | `SessionWorld`: whether the game's second mode runs (the replay, by the mapping's reading; 4a group 2 uses it) |
| `func_800DB9B0` | 21 | `CutsceneWorld::in_cutscene` (committed) |
| `func_800CE88C`, `func_800CE8D8`, `func_800CEAD0`, `func_800CEAA8` | 29, 28, 19, 15 | `TimerWorld`, *four methods* (`func_800CE88C` is 4b group 2's `enable_timer`, F11; `show_timer` is `func_800CEBD8`: P4-01) |
| `func_8010B990` | 42 | `PhysicsWorld`, *one method* |
| `func_800BF744`, `func_800BEA88` | 18, 16 | `SceneWorld`, *the map layer's switch and one more* |
| `func_800BEF00` | 22 | `GeometryWorld::floor_below` (4a, 4b) |
| `func_800D2498`, `func_800D24E8` | 26, 14 | `UiWorld::show_counter`, *the counter's setter* |
| `func_800C0638`, `func_800C01A8` | 17, 15 | `DialogWorld::dialog_active`, *one more* |
| `func_800E15CC`, `func_800E1610` | 19, 18 | `CameraWorld`, *the shake's two starters*: 4b-3's `start_shake(axis, amplitude, decay)` and `start_shake_at(axis, amplitude, decay, position)` (P2-163) |
| `func_800FC660`, `func_800FC6B0`, `func_800FDC28` | 48, 40, 29 | `MusicWorld::start_track` and two siblings (4a groups 2 and 3) |
| `func_800C4350`, `func_800C4AF0`, `func_800C4140`, `func_800C31DC`, `func_800C3F48`, `func_8010D930`, `func_800C3BDC` | 30, 28, 27, 22, 17, 17, 14 | `SoundWorld` (4a group 1 owns; R-up for the ones it has not) |
| `func_800BABB8`, `func_800BBCB8`, `func_800B53A4`, `func_800BA3FC`, `func_800BA994` | 102, 94, 57, 17, 15 | `ParticleWorld` (4a group 1) |
| `func_800C8A98`, `func_800C8CB8`, `func_800C8E84`, `func_800C8B84`, `func_800C8E54`, `func_800C8F64` | 40, 40, 36, 23, 22, 15 | `LightingWorld`: a kind's point light (make, place, colour, radius, free) |
| `func_800DF830`, `func_800DE448`, `func_800DBEFC`, `func_800DE498`, `_glid_entrypoint_0` | 28, 18, 17, 14, 19 | `ModelRenderWorld`; `bt_render::model::points` direct (4a) |
| `func_800D674C` | 34 | `ModelWorld::cached_asset` (committed) |
| `func_800E3980` | 23 | `ViewWorld::camera_position` (4b's Q-4b-3) |
| `func_80018820`, `func_80016B30` | 34, 17 | `EngineWorld`: the rumble and the input (4a group 3) |
| `bt_core::math` (106 functions), `bt_core::time` (15) | 298, 229 | direct; the frame time and the random numbers through `EngineWorld` |

Ten callees have no definition in the decompiled C (assembly only); the
frequent ones are ported lower functions (`func_800136E4`, the angle
wrap; `func_800DF744`, `func_800BA22C`, `func_800EFE50`, `func_800EFB24`,
`func_80013970`, `func_800138D0`, `func_800C8D4C`), reached by R-lower.

### 5.2 Shared functions of wave 5 — fixed (home, owner, what the users plan against)

Functions of one group that another group calls (`calls5.py w5` and
`users`). The owner's plan gives the full signature in the first planning
round (§7.3); the users plan against it. What this plan read is fixed
here.

**F1 The door library** (`interactables::door`, owner 5a-1; 50 TUs).
`W: DoorWorld`; every function takes `world: &mut W, actor: ActorIndex`
first.

| Original | Rust item | Contract |
|---|---|---|
| `chdoormake_entrypoint_0`, `_1` **[D]** | `make_yaw(…, angle: f32, options: DoorOptions, flag: Option<GameFlag>) -> DoorStart`, `make_pitch(…)` | makes the block for a door that turns about its yaw or pitch by `angle` from where it stands. Both pass their callers' third and fourth argument on to the common builder without declaring the fourth (4a's Q-4a-14: the owner confirms from the assembly) |
| `chdoormake_entrypoint_3`, `_2` | `make_sliding(…, yaw: f32, pitch: f32, distance: f32, options, flag) -> DoorStart`, `make_rolling(…)` | a door that slides to a point `distance` away along the two angles; the second also rolls by the distance over its model's radius. The conversion of the two poses to whole units can stop: after the block's first stores (O9: the owner names the input) |
| `chdoormake_entrypoint_4` | `make_fading(…, options, flag) -> DoorStart` | a door that fades |
| all five | – | `DoorStart::Deleted`: the flag says open and option bit 0 asks for deletion (the actor is marked); `Open`: the door is put into its open pose and its open state; `Closed` |
| `chdoormake_entrypoint_5`, `_6`, `_7` | `set_move_time(…, seconds: f32)`, `set_open_delay`, `set_close_delay` | stored in 1/256 s as `i16` (raw; the conversion can stop, before the one store) |
| `chdoormake_entrypoint_8` | `use_sound_preset(…, preset: usize)` | copies three records of `DoorData::sound_presets` into the block |
| `chdoormake_entrypoint_9` to `_12` | `set_event(…, index: usize, kind: u8, value: i16)`, `set_event_flag(…, index, flag: GameFlag)`, `set_event_delay(…, index, seconds: f32)`, `set_event_cutscene(…, index, cutscene: u8)` | the two event records of the block (opening and closing): a camera shot or cutscene that goes with the motion; the owner names the record's fields |
| `chdoor_entrypoint_0` | `update(world, actor)` | a hook: the state machine on the actor's state number (closed, delay, opening, open, delay, closing, two locked states), the pose from the timer, the sounds; sends two messages to its own actor when a motion ends |
| `chdoor_entrypoint_1` | `on_message(world, actor, message: Message, argument: i32) -> i32` | a hook: open, close, the cutscene's and the player's messages |

**F2 The switch library** (`interactables::switch`, owner 5a-2; 41 TUs).
`W: SwitchWorld, S: Embeds<Switch> + Default`.

| Original | Rust item | Contract |
|---|---|---|
| `chswitch_entrypoint_7` | `bind_flag::<W, S>(world, actor, flag: GameFlag) -> bool` | stores the flag, sets the switch's other words and the actor's two timers to their start values, starts the pressed or the idle animation by the flag's state; whether the flag is set |
| `chswitch_entrypoint_6` | `update::<W, S>(world, actor)` | a hook: the four states (idle, going down, down, coming up), the two timers, the flag's set and clear, messages 7 and 8 to its own actor |
| `chswitch_entrypoint_10` | `on_message::<W, S>(world, actor, message, argument) -> i32` | a hook |
| `chswitch_entrypoint_8`, `_9` | `set_pressers::<W, S>(world, actor, …)`, `deactivate_when_pressed::<W, S>(world, actor)` | who may press (the mask the press message tests the player's transformation with); the word that makes the pressed switch inactive. The owner confirms both names from the readers |
| `chswitch_entrypoint_0` to `_5`, `_11` to `_14` | owner | the three tables of collision handlers (Q-5-6), the egg-hit and the timed switch |

**F3 Others**

| Original | Home, owner | Users | Fixed here |
|---|---|---|---|
| `_chmrtannoy_entrypoint_0` (one function, 13 TUs) | `world::environments::grunty_industries::tannoy`, 5d-1 | 5a-1, 5a-2, 5a-4, 5b-2, 5c-9, 5c-10 | `announce<W: TannoyWorld>(world: &mut W)` with the bundle `TannoyWorld = SoundWorld + CutsceneWorld` (P1-07: the delayed voice is 4b-4's `CutsceneWorld::play_sound_later`; the callers' bundles name `TannoyWorld`): the jingle and its delayed second voice; no state |
| `_chmumbopad_entrypoint_0` (10 TUs) | `interactables::mumbo_pad`, 5a-2 | 5c-2, 5c-4, 5d-1, 5d-2, 5d-4 | `MumboPadWorld::spell_target(pad: MumboPad) -> …` (P2-169: the method 4d T2 calls, R-up): the row of the pad's table a spell's target asks for; the owner fixes the result |
| `_chglowbo_entrypoint_*` (2 entry points, 10 TUs) | `collectibles::glowbo`, 5a-5 | 5a-2, 5c-1, 5c-2, 5c-4, 5d-1, 5d-2, 5d-4 | owner; `GlowboWorld::queue_glowbo_reward()` (`_chglowbo_entrypoint_6`) as 4d T2 calls it (P2-169) |
| `_chjigsawcollect_entrypoint_1` (3 TUs) | `collectibles::jiggy::collect`, 5a-5 | 5d-3 | `start(world, spawner: ActorIndex, jiggy: CollectibleRef, …)`; owner |
| `_chlifeforcespell_entrypoint_*` (3 TUs) | `interactables::mumbo_pad::spells::life_force`, 5a-2 | 5c-2, 5c-4 | owner |
| `_sucoaster*` (39 entry points; 20 TUs, three of them outside 5b-1) | `actors::enemies::ai`, 5b-1 | 5b-4 (2 TUs), 5b-8 (1 TU) | `walker::start::<W, S>(world, actor, …) -> bool` (`_sucoaster_entrypoint_0`: makes the walker's block with room for the member's `S`; `true` the first time), `walker::update`, `walker::on_message`, `walker::hit_handlers` as hooks; the rest by the owner |
| `_susubgame_entrypoint_*` (12; 17 TUs), `_sumultiscore_entrypoint_*` (13; 8 TUs), `_chscorepoints_entrypoint_2` (9 TUs), `func_800D2054`, `func_800D211C` (15, 14 TUs), `func_800AA20C` (8 TUs) | `subsystems::minigame` and its two leaves, 5c-6 | T16 to T19's users | `MinigameWorld` (T19); the sub game's functions take `&mut SubGame`; the methods of the scratch crate's `shared.rs` are the names for the six callees this plan read |
| the functions of `collectibles` (52 callees, 122 TUs) | `bt_game_core::collectibles`, 5a-5 | all groups, 4a, 4b | `CollectiblesWorld`: `is_spawned` (`func_800D0A9C`, 39 TUs; was `is_collected`), `collected_state` (`func_800D0B68`, 27; the value as it is: -1, 0, 1; was `spawned_state`; P1-24), `mark_collected` (`func_800D0BD4`, 12), `collected_count` (`func_800D035C`, 10), `spawn_collectible` (`func_800D1000`, 44; through the deferred calls), `item_count` (`func_800D1A04`, 15), `add_items(item, delta)` (`func_800D175C`, 9; the delta signed; `func_800D1844` and `func_800D1824` are its two fixed-argument forms and merge with it as the aliases `show_item` = `add_items(item, 0)` and `use_item` = `add_items(item, -1)`, P2-01) |
| `_sujiggy_entrypoint_*` (9 TUs of 5a-1 and others) | `subsystems::progress::world_unlocks` (4d) and `minigame::jiggywiggy_challenge` (5c-11): one TU, two modules | 5a-1, 5a-4, 5c-5, 5d-4 | the world-unlock part is 4d's (demand); the challenge's part is 5c-11's |
| `_chelectricfence_entrypoint_*` (10 TUs) | `subsystems::effects::electric_sparks` (4d); the fence kind is 5a-2's | 5a-1, 5b-2, 5b-4, 5b-5, 5b-7, 5d-1, 5d-2 | demand on 4d |

### 5.3 The demand on 4a to 4d and `bt_game` (R-up) — the tables for the other planners

`calls5.py demand` (written to `workers/p5/scratch/out/demand.txt`, one
row per callee: sub-wave, module, original, TUs, and whether a plan of 4a
to 4c contains the original's name). "Named" is an upper bound: the name
occurs in a plan, not always as a trait method.

| Sub-wave | Callees of wave 5 | Named in a 4a to 4c plan | To do |
|---|---:|---:|---|
| 4a | 342 | 207 | the 135 others are kit entry points and framework functions that only kinds call (`kit::talk` 12, `kit::find` 12, `kit::util` 10, `kit::audio` 8, `kit::fade` 7, `kit::multi` 7, `kit::joy` 6, `kit::link` 6, `kit::route` 6, `expression` 12, …): 4a's group plans port them all (they are in the mapping); the kinds call them directly, so no method is missing, only the check of each signature against its callers in wave 5 (the 4a plan check) |
| 4b | 177 | 42 | 135 methods to add by R-up, most in `subsystems::camera` (26), `subsystems::paths` (13), `subsystems::timers` (12), `subsystems::progress` (10), `world::scene` (9), `subsystems::ui` (8), `subsystems::dialog` (8), `subsystems::physics` (8), `subsystems::effects` (8), `world::mesh_fx` (7), `world::spatial` (7) |
| 4c | 209 | 176 | 33 methods by R-outside (the derived names of 4c §5.1) |
| 4d | 366 | 15 | the table below |
| `bt_game` | 42 | 5 | `session` (12 callees, 43 TUs), `session::replay` (13; the three of `gcfrontend` that 22 to 26 TUs call end a minigame or a boss fight in the replay mode), `session::multiplayer` (17): `SessionWorld`, named by the unit of `bt_game` that ports them; the kinds' groups list what they call |

**For the 4d planner: what the kinds call in 4d's modules** (TUs of wave
5 in brackets; entry points with 14 TUs or more are named, the module's
count is of all its callees; the methods' names are 4d's):

| Module (mapping) | Callees | TUs | The frequent ones |
|---|---:|---:|---|
| `subsystems::combat` | 4 | 182 | `func_80108ED0` (178): the handlers' getter that descriptors name |
| `subsystems::camera::pod` | 35 | 150 | `_capod_entrypoint_13` (110), `_14` (52), `_2` (32), `_3` (32), `_8` (31), `_7` (30), `_6` (26): a kind starts and ends a scripted shot on its marker |
| `subsystems::cutscene::director` | 15 | 144 | `_glcutDll_entrypoint_20` (77), `_19` (50), `_6` (47), `_17` (24) |
| `subsystems::dialog::camera` | 7 | 74 | `_gcdialogcamera_entrypoint_3` (69), `_8` (31), `_4` (28), `_0` (22), `_5` (18) |
| `subsystems::physics::deflect` | 5 | 57 | `_sudeflect_entrypoint_1` (31), `_0` (27) |
| `world::spatial::prop_search` | 10 | 57 | `_gccubesearch_entrypoint_9` (25; 4a §15 names it `props_with_id`) |
| `subsystems::effects::exploder` and `::skeleton` | 20 | 65 | `_chexploder_entrypoint_3` (44), `_6` (19), `_9` (18), `_12` (15); the breakables configure the exploder actor a reply register names; the names are 4d L5's (P2-167): `EffectsWorld::explode`, `explode_at`, `explode_model`, the `set_exploder_*` setters, `keep_exploder_bones`, `drop_exploder_bones` (F15 to F21), the skeleton's `set_skeleton_*`, `explode_skeleton`, `explode_skeleton_at`, `explode_skeleton_at_short` (F37 to F41), the target an `ActorIndex` |
| `world::transit::goto` | 3 | 27 | `_gcgoto_entrypoint_1` (24) |
| `subsystems::ui::intro_text` | 3 | 26 | `_chintrotext_entrypoint_1` (19), `_2` (17) |
| `subsystems::effects::sparkle`, `::lights::fader`, `::appear_fx`, `::mumbo_magic`, `::electric_sparks`, `::generic_presets`, `::water`, `::fire`, `::egg_effects` | 4, 1, 2, 27, 2, 3, 6, 6, 6 | 17, 16, 13, 11, 10, 7, 7, 4, 2 | `_chlightfader_entrypoint_1` (16); `appear_fx`: 4d L5's `EffectsWorld::appear_effect`, `appear_effect_now` (P2-167, the target an `ActorIndex`) |
| `subsystems::ui::option_menu` | 48 | 9 | the warp pads, Chuffy, the jukebox, the quiz, Cheato |
| `subsystems::paths::find`, `::timed_spline`, `::spline_follower` | 3, 14, 16 | 13, 2, 1 | – |
| `subsystems::progress::world_unlocks` | 10 | 14 | `_sujiggy_entrypoint_20` (the world-entry doors) |
| `subsystems::physics::bounce`, `subsystems::dialog::first_time`, `subsystems::dialog::zoombox`, `subsystems::camera::player_camera`, `world::mesh_fx::registry`, `actors::player::states` | 5, 1, 20, 4, 4, 6 | 8, 8, 1, 10, 11, 15 | – |

The kinds also call the player's passengers (`kit::taxi`,
`su/baddie/taxi.c`: 7 TUs), which 4c gives to `player::abilities`, and
`_plsu_entrypoint_*` (19 TUs: who stands on an actor).

## 6. The families of near copies — fixed (the form of each)

What the near-copy survey and the reading found. **Three forms**, and
which family takes which:

- **R-param (one parameterised module).** Where the members' functions
  are the same statements up to literals: shared generic functions that
  take a `&Params` (a `const` of the module when the original has
  literals, a row of a ROM table when it has a table), and per member one
  thin hook per slot that passes its parameters
  (`fn castle_first_update<W>(world, actor) { first_update(world, actor,
  &CASTLE) }`). Every original function keeps an entry point and its
  alias (PORTING_GUIDE §6.8); the shared function carries all aliases.
- **R-lib (a library and its members).** Where the members call the same
  functions but differ in what they do around the calls (conditions,
  order, extra hooks): the library is a module of generic functions, each
  member a small module of its own (§3.3). No options struct that
  enumerates the members' differences.
- **R-rows (rows of a typed table).** Where the original itself has one
  kind (or one function) over a table of its initialised data: the table
  is ROM content loaded into `<Module>Data`, the kind reads its row by
  the original's key (the map, the placement's variant, the actor id).
- **Copies that differ** (the twins of ARCHITECTURE §4.14 that the survey
  shows to share only single functions) stay separate modules; each
  function they share exactly becomes one function in the pair's common
  module with both aliases (PORTING_GUIDE §6.7), named in the group's
  plan with the difference of the rest.

| Id | Family | Members | What varies (as types and names) | Form |
|---|---|---|---|---|
| N-1 | **Doors on the door library** | 50 TUs call `ch/doormake` and `ch/door`: 26 in 5a-1 (the slab, the lobby doors of GGM and GI, the station doors of five worlds, the world-entry gates of JRL, MT, GI and WW, the temple's doors, the arch grill, the lift doors, …) and 24 elsewhere (the bosses' arena doors of Klungo, Lord Woo Fak Fak, Mr. Patch, Targitzan, Weldar, Terry; the dodgems' doors; the hot pool's plug, the ice station, the saucer's door, the temple's door of Jiggywiggy, …). Read in full: the slab, GGM's lobby door | the motion (`DoorMotion`) and its angle or offset, `DoorOptions`, the flag, three times, the sound preset, the two event records; the member's own conditions before the builder, its own update or message hook around the library's | R-lib. Members of one TU whose builder reads a table of the TU (the temple's internal doors, Klungo's doors, the dino switches' doors) are R-rows inside R-lib |
| N-2 | **Switches on the switch library** | 41 TUs call `ch/swit`: 8 in 5a-2, 13 in 5a-1 (a door's switch lives in the door's module), 20 elsewhere. Read in full: the slab switch, the Witchyworld shock-pad switch | the flag, who may press, what the press does (a message to an actor id, a camera shot, a cutscene in a map), the member's own words of the local block | R-lib with R-embed |
| N-3 | **Linked switches** (a switch whose own code is "bind the flag; on the press message send one message to one actor id and start one shot or cutscene") | the survey's pairs: the slab switch and the HFP entrance bridge's switch (0.88); the three drawbridge switches and the three arch-grill switches (0.75); the train-station switches of TDL and HFP (alike up to literals); candidates the group checks: the IoH station switch, the waterfall grill's, the perspex box's, the GGM grill's two, the rising columns', the power hut's light switch | `LinkedSwitchParams { flag: GameFlag, press: … }` with the press's target (actor id and message, or map and cutscene, or a shot) | R-param inside `interactables::switch` for the members whose message hooks are the same statements (5a-2's `LinkedSwitch`, with `library_on_press: bool`, false for the slab switch, the HFP bridge switch and 5d-1's trash compactor switch: P1-16); a member that does more stays a member of N-2 (5d-3's five switches, 5d-1's two). The members' mapping targets keep their modules (a thin module per member that names its parameters) |
| N-4 | **Shock-pad switches** | `ch/castleshockpadswit.c`, `ch/witchy/shockpadswitch.c` (one differing line of 68) | the flag and the camera shot | R-param: `interactables::shock_pad_switch`, two entries |
| N-5 | **World-entry barriers** | `ch/lava/entrydoor.c`, `ch/mine/entrygrille.c`, `ch/terryteeth.c` (read: two of three) | the world's number, the "world opened" flag, the cutscene, the scripts of debris and sound | R-param: `interactables::world_entry_doors::barrier`, three entries. The four doormake gates of the same module are members of N-1 (JRL's and WW's, GI's and WW's share one function each) |
| N-6 | **Landing mats** | `ch/crashmat.c`, `ch/jellycastle.c` (the same code, the same sound; two descriptors) | nothing but the descriptor's data | one kind module (`interactables::crash_mat`) with two entries and one update hook that carries both aliases; the jelly castle's mapping target moves there (52 lines from 5d-1 to 5a-2; the sums of §7 count it under 5d-1 as mapped) |
| N-7 | **Mole spots** | the nine `ch/mole/_*.c` (read: one): a message hook, a first update and an update that pass the TU's move table to `su/mole` | the move table (ROM rows); the overworld's spot has one more case in its message hook, MT's TU also holds the intro trigger | R-param: `actors::npc::mole::spots`, `MoleSpot` an enum key with the rows (the move tables) in `MoleSpotsData` (ROM rows cannot sit in a `const`, K6); one `mole::state` for both kinds (P2-04); the overworld's message hook is its own function |
| N-8 | **Walkers and flyers on the shared AI** | walkers: `ch/bigfoot`, `ch/lagoon/pirate`, `ch/warriorbaddy`, `ch/factory/goblin`, `ch/fair/groundworker`, `ch/dino/coaster`, `ch/2dbaddy`, `ch/hillbilly`, `ch/digger/ground` (and one TU of 5b-8); flyers: `ch/lilterry`, `ch/zubba`, `ch/fire/imp`, `ch/digger/fly`. Read in full: Bigfoot, the pirate, the warrior, Lil Terry | the walker's or flyer's kind (a row of the library's table, found by the actor id), the scale and the collision scale the member sets, a ring of particles on one message, the member's own states (the hillbilly, the 2D baddy) | R-lib with R-embed. The members of one to three functions share one file (`actors::enemies::walkers`, `flyers`), each a kind of its own |
| N-9 | **JRL's map sections** | `gc/mapsects/_lagoonbot.c`, `_lagoonmid.c` (1.00), `_lagoontop.c` | the sections' models, boxes and neighbours (literals of the code) | R-param: one function over a `const` list per map; not kinds |
| N-10 | **Kickball** | `ch/collballcontrol.c` (2,375 lines), `ch/stoneballcontrol.c` (2,471), over `su/kickball.c` | nine functions are the same shape (the survey's list), the rest differs | copies that differ: `minigame::kickball::{colosseum, mayan}` over `minigame::kickball`; the twins share 42 functions, not nine: every pair is one function in `kickball::{controller, ball, kicker}` with both aliases, tested against both originals; the kickers' updates are shared steps with two short heads (P1-14) |
| N-11 | **Food stands** | `ch/burgerstand.c`, `ch/friesstand.c` | two functions the same shape | copies that differ, with `witchyworld::food_stands` as the common module |
| N-12 | **Boggy's kids** | `ch/boggy/boy.c`, `girl.c`, `fatboy.c`, `kids.c` | one function the same shape (the expression's set-up, which a Skivvy and the fries stand repeat) | copies that differ over `boggy_kids::common` |
| N-13 | **Canary Mary's two races** | `ch/handcart.c`, `ch/clockworkmouse.c` | five small functions the same shape (5c-8 found 36) | an R-param merge over `trait Race`: the shared functions once, the differing functions per race (P1-15; the vehicle state types differ) |
| N-14 | **Score games with a round's result** | `ch/balloonburst.c`, `ch/hoopswoop.c` (five functions the same shape), `ch/monsterinterior.c` (one of them), `ch/factory/twinklies.c` (two small ones with `monsterinterior`) | the jiggy, the record, the score to reach, the lines of the result's dialog | copies that differ; the shared functions are helpers of the shell (T20, owner 5c-6) |
| N-15 | **Simple pickups** | `ch/doubloon.c`, `ch/bigtopticket.c` (0.62; read in full), and by their summaries the Cheato page, the empty honeycomb, the dummy jiggy, the ice key, the eggs | the item, the category, the first-time dialog, the jingle, the sparkle, the motion (spin, sink) | copies that differ over a helper of `collectibles::pickups` for the collection's steps; one group (5a-5) decides the helper |
| N-16 | **Breakables on the exploder** | 65 TUs call `ch/exploder` or `ch/skeletonexplode`, 24 of them in 5a-3. Read in full: the Talon Torpedo wall, the cracked arch wall, the TNT hut | which message breaks it, the debris kind and the point of the explosion, the exploder's settings on the "destroyed" message, the scripts, the flag and where it comes from (a literal, the placement's value, a table), the member's extras | R-lib over 4d's exploder: separate kinds; the steps that repeat (the "destroyed" message's settings of the exploder the reply register names, the burst of particles and sound) are helpers of `interactables::breakables`, owner 5a-3. A sub-family whose message hooks turn out the same statements is R-param by 5a-3's plan |

**The original's own tables (R-rows)**, by the mapping's summaries: the
nests (14 types), the thrown pickups (11 kinds), the footwear (5), the
Mumbo pad (17 pads), the dino switches, the Bill Drill plates, the roof
breakables, the icicles, Seemee's items, the crate's contents, the jiggy
of pieces, the lagoon's breakables, the warp pads, Klungo's fights, the
power huts' configurations, the walker's and the flyer's kinds, the
quiz's contestants.

**Not families** (checked by the survey; no shared code beyond single
small functions): the bosses among each other; the projectiles (the
fireballs of Grunty, Weldar and the dragons, the phial, the flare, the
darts); the NPCs with a dialog and a reward. They are grouped by likeness
of kind in §7, not merged. Two groups that find a shared shape there
raise a question against this plan.

## 7. The cut into groups — fixed (F6)

### 7.1 The 28 groups

Sums from the mapping (`groups.py`; a TU's lines by the share of its
functions, as the survey). The four sub-waves are the draft's; inside
them the groups are cut by likeness of kind, the environments by level
(their set pieces share a level's flags, maps and helpers, and nothing
across levels).

| Group | Content | Functions | Lines |
|---|---|---:|---:|
| 5a-1 | **doors**: the door library and the interactables built on it (the arch grill, the station doors, the world-entry doors, the temple's doors, the lobby and lift doors, …), with their switches | 280 | 7,142 |
| 5a-2 | **switches, pads and warps**: the switch library, the switch sets (drawbridge, dino, shock pad, perspex box, link grills, Superstash, wall crusher), the Mumbo pad with its spells, the move, split-up and warp pads, the warp silos, the small triggers (climb base, signpost, footwear, deflector, crash mat), the electric fence and Area 51's gate | 249 | 6,778 |
| 5a-3 | **breakables**: everything that an attack destroys through the exploder (boulders, walls, grates, crates, the beehives, the TNT targets, the ice cubes, the dirt piles, …) | 192 | 5,119 |
| 5a-4 | **machines, lifts and vehicles**: the battery, the bubble elevator, the cable car, the cannon, the dumbwaiter, the fire torches, the fan, the onion platforms, the UFO's generators, the coin box, the beanstalk patch | 150 | 4,502 |
| 5a-5 | **collectibles**: the registry and the inventory (core), the map set-up, and every collectible kind | 293 | 7,370 |
| 5b-1 | **the shared enemy AI and its users**: `enemies::ai` (walker, flyer, their tables, hit, input control) and the kinds built on it, Hag 1's minions among them | 169 | 5,845 |
| 5b-2 | **route walkers and chasers** with state machines of their own on the kit's route and chase: Minjo, the crystal, flower and seaweed baddies, the shovel, nuts and bolts, the caveman, Biggafoot, the robots, the oil drums, the toxic cloud, the one-armed bandit | 188 | 7,009 |
| 5b-3 | **stationary, aquatic and trap enemies**: anemone, boxing glove, Chompa, the eel, the eyeball plant, the gargoyle, the lava hand, the octopus, the piranhas, the pufferfish, the quicksand baddy, the stomping foot, the dart gun, the TNT box, the wall snake | 188 | 7,088 |
| 5b-4 | **Hag 1** (without its minions) | 197 | 5,874 |
| 5b-5 | **Klungo, Mingy Jongo, Grunty's fireballs** | 145 | 5,526 |
| 5b-6 | **the dragon brothers and Terry** | 143 | 5,283 |
| 5b-7 | **Weldar and Old King Coal** | 136 | 4,647 |
| 5b-8 | **Mr. Patch, Lord Woo Fak Fak, Targitzan** | 164 | 5,545 |
| 5c-1 | **mentors**: Jamjars and the mole (the shared logic, the hill, the nine spots, the training), Mumbo, Humba Wumba, Honey B, Dingpot | 196 | 5,586 |
| 5c-2 | **families I**: the alien family, Boggy with his kids and Mrs. Boggy, the Styracosaurus family and the baby dinosaur | 203 | 6,996 |
| 5c-3 | **families II and groups**: Bottles' family, the Oogle Boogles, the Unga Bungas, Tiptup, the Skivvies, the piglets, Bovina and her flies, the UFO's aliens | 192 | 5,072 |
| 5c-4 | **escorts**: characters that are carried, ride or travel (Chuffy, Sabreman, Floaty, Roysten, Heggy, Gobi, George, Seemee, Dippy) | 150 | 5,331 |
| 5c-5 | **talkers and traders**: characters whose code is a dialog tree with a trade or a reward (Cheato, Pawno, Madame Grunty, Master Jiggywiggy, King Jingaling, Bullion Bill and Dilberta, the captains, Conga, the officials and guards, Jolly Roger and Maggie, Loggo, Squits, Ssslumber, Stony) | 248 | 7,115 |
| 5c-6 | **the minigame shell and the Tower of Tragedy**: the records, the tournament, the scoreboard, the sub game, the score popup (the shell), and the quiz | 222 | 6,099 |
| 5c-7 | **kickball** (the shared rules, the Mayan and the Colosseum game) | 162 | 5,346 |
| 5c-8 | **races**: Canary Mary's two races with Canary Mary herself, the dodgems | 188 | 5,977 |
| 5c-9 | **shooting games**: the Saucer of Peril, balloon burst, Hoop Hurry, the Zubbas' nest, the ordnance storage, Clinker's cavern | 224 | 6,941 |
| 5c-10 | **score games on the sub game**: Chompa's belly, Chris P. Bacon, the mini-sub challenge, the Pot o' Gold, the trash can, Twinkly packing | 172 | 6,473 |
| 5c-11 | **puzzle, sport and multiplayer games**: the Jiggywiggy challenge, Mr. Fit, the multiplayer shooter, the Cactus of Strength | 141 | 5,260 |
| 5d-1 | **Grunty Industries and Cloud Cuckooland** | 166 | 5,916 |
| 5d-2 | **Witchyworld, Mayahem Temple, the lair's window** | 235 | 5,681 |
| 5d-3 | **Jolly Roger's Lagoon and Hailfire Peaks** | 199 | 5,773 |
| 5d-4 | **Isle o' Hags, Glitter Gulch Mine, Terrydactyland** | 167 | 4,825 |
| | **all** | 5,359 | 166,118 |

Changes against the draft: Hag 1's minions go with the enemy AI (they are
two wrappers of it and a spawner); the enemies outside the AI are cut by
how they move, not by size; Mr. Patch joins Lord Woo Fak Fak and
Targitzan (the draft's last boss group was 3,577 lines); the NPCs are cut
by what their code is (a mentor, a family, an escort, a trader); Canary
Mary goes with her races (one TU); the minigames after the three the
draft names are cut by what the game is built on. The modules of each
group: `groups.py list`.

### 7.2 TUs that two groups share

Fourteen TUs have parts in two groups (and three in a group of wave 4).
Rule: each group reads the whole TU; the variables and tables both parts
use are owned by the group of the larger part, named in its plan, and the
other group plans against it in the second round.

| TU | Parts (group) |
|---|---|
| `ch/heggy.c` | Heggy (5c-4), the split-up cover (5a-3) |
| `ch/loggo.c` | Loggo (5c-5), his breakable (5a-3) |
| `ch/madamegrunty.c` | Madame Grunty (5c-5), her tent's door (5a-1) |
| `ch/factory/battery.c` | the battery (5a-4), its doors (5a-1) |
| `ch/factory/roofbits.c` | the roof breakables (5a-3), the roof doors (5a-1) |
| `ch/beanstalkseed.c` | the patch (5a-4), the seed (5a-5) |
| `ch/lakemonster.c` | Chompa (5b-3), the lake's platform (5d-4) |
| `ch/prisonbits.c` | Dilberta (5c-5), the prison compound (5d-2) |
| `ch/dippy.c` | Dippy (5c-4), his pool (5d-4) |
| `ch/poolkids.c` | the piglets (5c-3), their pool (5d-3) |
| `ch/jollyroger.c` | Jolly and Maggie (5c-5), the inn's door (5d-3) |
| `ch/lagoon/ufoint.c` | the aliens (5c-3), the generators (5a-4), the interior (5d-3) |
| `ch/masterjiggy.c` | Master Jiggywiggy (5c-5), the world-open effect (5d-4) |
| `ch/powerhutwity.c` | the power huts (5d-2), the dodgems' dome doors (5c-8) |
| `ch/electricfence.c`, `su/jiggy.c`, `ch/gameselect.c` | the fence (5a-2), the challenge (5c-11), the tournament's board (5c-6); the other part is wave 4's or `bt_game`'s |

### 7.3 5a to 5d need no interface plans of their own; they need two rounds

What groups of a sub-wave share beyond this plan is, in every case, a
library that one group owns and others use: the door and the switch
library, the Mumbo pad and the collectibles' service (5a), the enemy AI
(5b), the minigame shell (5c). An interface planner would have to read
the library in full to fix its functions, and the owning group reads it
in full again. Instead:

- **Round 1 (five groups, in parallel):** 5a-1 (doors), 5a-2 (switches,
  the Mumbo pad), 5a-5 (collectibles), 5b-1 (the enemy AI), 5c-6 (the
  minigame shell). Their plans give the full signatures of §5.2's
  functions; where a plan must change a row of §5.2, that is a question
  against this plan.
- **Round 2 (the other 23 groups):** with this plan and the five plans of
  round 1 as fixed input. 5d-1 owns one function others call (the
  tannoy's jingle, fixed in §5.2).
- **The porting** starts with unit K0 (§3.9) and the libraries; a
  member's unit comes after its library's.

5d shares nothing across its groups beyond this plan (the power huts and
the star spinner are both in 5d-2).

## 8. Names (ids N…) — fixed

4a's N1 to N33, 4b's and 4c's vocabularies hold. For the content:

| Id | Concept | Word | Not |
|---|---|---|---|
| N1 | what a kind module hands to the registry | **entry** (`KindEntry`); the function is `<kind>_entry` | registration, factory |
| N2 | the 0x20 bytes at actor +0x18 | the **local block** (`Actor::local`) | local data, actor data, user data |
| N3 | a block behind a handle at +0x82 | a **data block** (0, 1 or 2; `Actor::local_data`) | extra data, local data (alone), slot |
| N4 | the typed value a block holds | the kind's **state** (`impl KindState`); the type is named after the kind (`Slab`, `Door`), never `…Local` or `…Data` | data, locals, block (for the value) |
| N5 | a library's state inside a host's state | a **part** (`Embeds<Part>`) | component, mixin, base |
| N6 | code that several kinds are built on | a **library** (`door`, `switch`, `walker`); a kind built on it is a **member** | base class, parent, generic kind, Dll |
| N7 | kinds whose code is alike | a **family** | group (that is a planning unit), class |
| N8 | the trait that names what a module reaches | its **bundle** (`DoorWorld`) | context, environment, deps |
| N9 | the content's variables outside actors | **content state** (`Content`) | globals, statics |
| N10 | a module's tables from the ROM | its **data** (`DoorData`), a **row**, a **script** (sounds, particles) | config, params (for ROM tables), constants |
| N11 | literals of the code that vary between members | **parameters** (`…Params`) | config, options (that is a flag word) |
| N12 | the number at territory bits 15..10 | the actor's **state number**; a kind's values are its **states** | mode, phase (see N17), step |
| N13 | the float at +0x58 | the actor's **timer** | counter, clock, cooldown |
| N14 | the first hook of an actor | the **first update** (stage F) | init, setup |
| N15 | the actor at +0x3C | the **partner** (Q-5-5) | parent, owner, child, target |
| N16 | the actor that runs a minigame, a puzzle or a set piece and has no body | the **controller** | manager, director, game |
| N17 | a stretch of a boss fight between two of its dialogs | a **phase**; inside it the boss's **states** | stage, round |
| N18 | a boss's or a minigame's objects (projectiles, props, doors) | its **parts**, each a kind | bits, sub-actors, children |
| N19 | the shared minigame code | the **shell**: **records**, the **tournament**, the **scoreboard** with a **card** per player, the **sub game**, the **score popup** | bgame, multiscore, harness |
| N20 | one play of a minigame | a **round**; its result is the **outcome** | game (that is the minigame), match (kickball's own word) |
| N21 | a placed thing that is collected | a **collectible** (`CollectibleRef`); what the inventory counts is an **item** | pickup (those are the thrown ones of `ch/pickups`), object |
| N22 | the value a placement gives its actor (behaviour bits 15..7) | the **variant** | parameter, id, index, marker id |
| N23 | a scripted camera of `ca/pod` | a **shot** | pod, cutscene (that is the director's), camera |
| N24 | an actor that is destroyed by an attack through the exploder | a **breakable**; the exploder's pieces are **debris** | destructible, explodable |
| N25 | the shared walking and flying enemy code | the **walker**, the **flyer** | coaster, baddie AI, brain |

Abbreviations of the original are written out (R-5.3): `swit` is the
switch, `uffy` Chuffy, `eato` Cheato, `bgame` the sub game, `coaster` the
walker, `Dll` disappears, `bits` are parts.

## 9. For the specification and the adapter

- **A kind's hook as an entry.** Inputs: the actor array with the actor
  (and the actors its code reaches by marker), each with its marker; the
  message and its argument for a message hook. The kind's blocks are part
  of the actor: the local block's bytes, and per data block the handle and
  the block as an object of the case (§3.9 point 2).
- **The adapter of a state type** is a model of its block: every field
  with its offset, width and conversion; a marker in a block is a
  reference to a marker object of the case; a light, an emitter or a
  buffer the port owns is derived from the state (the handle's bytes are
  the adapter's, O10). Bytes no field names are kept from the input.
  `Default` must map to zeros: one unit test per state type.
- **A library's model is shared**: the adapter of `Door` lives with the
  library's tests and the members' adapters use it.
- **Values for the fields under O1 to O3**: a state number outside the
  kind's states (the `switch` without a case); the raw words of a block
  that a library and a member share (a member's words must survive the
  library's hook and the other way round: a case with both filled); the
  integer views of `target_pitch` and `target_yaw` with bit patterns that
  are not small numbers (Q-5-4).
- **The actor's timer**: the band around zero for both step functions
  (a timer at 0, just above 0, at the frame's delta, just above it), and
  the thresholds a kind compares it with (the door's sound at a fixed
  time before the end: the values on both sides).
- **Stubs**: every service method (O13: `"random_bool"` for a test, a
  drawn value for "as it is"); the kit and the libraries run under
  `allow`, and their own callees are stubs, taken from their units'
  specifications; a spawn's stub hands out an actor object whose marker
  the kind may store; a message's target is a callback stub of its kind's
  hook (I19).
- **Random numbers**: a kind's draws are compared through the seed; the
  kit functions under `allow` draw too, so their order is part of the
  kind's contract table.
- **What only unit tests cover**: the entry and the descriptor (the hooks
  in their slots: a test per kind compares the descriptor's hooks with
  the functions the original's descriptor names, through the registry's
  comparison of §3.8); a bundle's completeness is the compiler's.
- **ROM tables**: a kind's cases take the tables from the image the
  original runs on (the overlay's data), mapped into `<Module>Data` by
  the adapter; no test holds a table's values (PORTING_GUIDE §8).
- **The runner**: whether an overlay's functions can be entries with the
  overlay loaded and its entry points resolved is the trial's first step;
  a missing harness feature is reported, not designed around.
  Since the runner's steps I20 to I27 (P1-01; VERIFICATION §3): a
  function that calls into a second overlay names it in `overlays`
  (I20); a function address as case data is a `fn` input (I21); a
  nullable `ptr` field is drawn NULL too (I22); a stub whose answer
  changes from call to call takes `values` or `per_call` (I23). A case
  that needs one of these is written with it.

## 10. Considered and rejected

- **Raw bytes with typed views for the kind's state** (Q-4a-3 (a)): §3.2.
- **A side table of states by marker** (Q-4a-3 (c)): §3.2.
- **One state object per actor** that holds all four blocks: the
  libraries could not find their part; the adapter could not map block
  for block.
- **Taking the state out of the actor for the length of a hook** (so that
  the hook has `&mut state` beside `&mut world`): a message the hook
  sends to its own actor, or a kit function that reads the block, would
  find the block empty; the original has no such window. R-local.
- **Copying the whole state out and storing it back at the hook's end:**
  the same window in the other direction (a callee's write is
  overwritten), and the stores would all happen at the end, behind every
  stop point (O6).
- **A closed enum of all kinds' states:** closes the set of kinds
  (R-8.4), and `bt_game_core` does not know the kinds.
- **`trait ActorKind` implemented per kind** (ARCHITECTURE §4.14's
  wording): stage F decided the descriptor (A4); a kind is a module with
  an entry.
- **Concrete `&mut World` in the hooks** (D-27's sentence): §3.4.
- **One bundle for the whole content** (`ContentServices` with every
  trait): every kind's adapter would implement every trait; the 4a plan
  rejected the same for the framework.
- **A state trait per content module** (4b's pattern): about 150 traits
  for leaves that nothing below them calls; one `Content` with public
  fields serves the adapters as `Framework` does.
- **`FrameworkWorld` for the kit** (every kit function a trait method):
  about 250 methods on one trait or 30 traits that mirror the kit's
  modules, and the kinds' tests would not run the kit; the kit is the
  kinds' library (Q-5-3 has it as option (b)).
- **A parameterised module with an options struct for the doors, the
  switches or the breakables:** the members differ in conditions and
  order around the library's calls; an options struct would enumerate
  the members (and the oracle compares the order of every call).
- **The descriptor's data as Rust constants** (`static INFO` with the
  ids and flags written out, stage F's sketch): initialised data,
  R-1.10.
- **Merging the twins of ARCHITECTURE §4.14 into one module each** (the
  kickballs, the food stands, Boggy's kids): the survey shows single
  shared functions among hundreds of differing lines.
- **Interface plans for 5a to 5d:** §7.3.
- **A shared type for boss phases or for projectiles:** no shared code
  was found; a word (N17) and a grouping, no type.

## 11. Open questions (ids Q-5-…)

- **Q-5-1. Q-4a-3 as decided here changes committed and planned code.**
  Blocks: K1, every kind. Options: (a) as §3.2: `Actor::local: KindBlock`
  and `Actor::local_data: [KindBlock; 3]`; stage F's three data-block
  functions re-signed over `RawLocal`; the constructor makes the
  descriptor's data blocks through `ActorInfo::data_blocks`; 4a group 1's
  three views by R-view; done as unit K0 before wave 5, after the oracle
  trial of §3.9. (b) typed states for the local block only, the data
  blocks stay `Vec<u8>` with views (the fallback of §3.9). (c) Q-4a-3's
  (a) throughout. Recommended: (a). Assumed: (a).
- **Q-5-2. Kinds generic over the world; the concrete `World` in
  `bt_game`.** D-27 says "content takes `&mut World`" and puts `World`
  into `bt_game_core`. Blocks: K3, K6. Options: (a) as §3.4 and §3.7:
  hooks generic with bundles, `Content` behind `ContentWorld`, the one
  concrete `World` in `bt_game` with the core's states and `Content` as
  fields; D-27's point 3 is reworded. (b) `World` in `bt_game_core`,
  generic over the content's state (`World<C>`), kinds take
  `&mut World<Content>`; the oracle then cannot stub a kind's calls into
  the core. Recommended: (a). Assumed: (a).
- **Q-5-3. How the content reaches the framework and the kit.** Blocks:
  K4, every bundle. Options: (a) as §3.5: the kit and the actor's body
  directly, run for real in the kinds' tests; the functions that
  construct, spawn, acquire resources or run the frame through
  `FrameworkWorld`; (b) everything through `FrameworkWorld` (R-reach of
  4b to the letter: the crate boundary is a trait boundary), the kit's
  about 250 functions as trait methods and stubs; (c) everything
  directly, the spawns included (a kind's test then needs the registry
  and the spawned kind's hooks as callbacks). Recommended: (a): the kit
  is what the kinds are made of, its functions are small and their own
  callees are the natural stubs; the spawn family is where a direct call
  would pull the population's whole machinery into every test. Assumed:
  (a).
- **Q-5-4. Integers in the actor's float fields** (`target_pitch`,
  `target_yaw`, a few in `timer`; about 100 uses in 60 TUs, the switch
  library among them). Options: (a) the fields stay `f32` (4a group 1);
  a kind reads and writes its integer through `word_of` /
  `float_of_word` (`to_bits` / `from_bits`) behind a view it names; the
  oracle's specials include bit patterns of signalling NaNs, which Rust
  passes unchanged on the port's targets. (b) the three fields become a
  newtype over the word with `as_f32` and `as_i32` views, which changes
  4a group 1's rotation functions. Recommended: (a). Assumed: (a).
- **Q-5-5. The name of actor +0x3C.** 4a group 2 plans `partner`, group 3
  `target`; 76 TUs of wave 5 use it for the other actor of a pair or a
  set (a ball's controller, a spawned part's maker, the door's twin).
  Recommended: `partner`. Assumed: `partner`.
- **Q-5-6. The kinds' own tables of collision handlers.** A descriptor's
  +0x2C names a getter of a handler table (the walker's hit handlers);
  the switch library has three tables and installs one at run time. 4a's
  form is `MarkerHandlers<W>` behind `HandlerWorld::marker_handlers
  (HandlersRef)`. Options: (a) each content module exposes its tables as
  functions (`fn hit_handlers<W>() -> MarkerHandlers<W>`), listed with
  the family's kinds; `bt_game` registers them in the lists' order;
  the content names each table's `HandlersRef` as a constant of
  `bt_game_content::handlers`, and a unit test of `bt_game` asserts that
  the registered positions are the constants; (b) `HandlersRef` becomes
  the function itself (a `fn() -> MarkerHandlers<W>` in the marker),
  which makes `Marker` generic over the world. Recommended: (a).
  Assumed: (a); group 5a-2 and 5b-1 plan against it.
- **Q-5-7. The registry's rows as code.** Which kind stands at which
  actor id is the content of `ge/markersDll.c`'s table of getters:
  initialised data that names functions. Options: (a) the rows are code
  (the pairs of §3.8, with the ids as constants of `actor_ids`), by 4b's
  R-hook: the association of an index with a function is taken from the
  C, the table is not copied; the comparison with the original's table
  is the registry's oracle test; (b) the table is read from the ROM and
  each getter's address is mapped to a kind by a second table of
  addresses in code, which is the same information twice. Recommended:
  (a). Assumed: (a).
- **Q-5-8. The jelly castle's module.** N-6 makes it a second entry of
  `interactables::crash_mat` (the code is the same function); the mapping
  has it under `world::environments::cloud_cuckooland`. Recommended: move
  the mapping's target; 5a-2 plans it. Assumed: moved.
- **Q-5-9. The specification's domain for a kind's state number and
  variant** (O5). A hook's `switch` on the state number has no case for
  most of the 64 values, and a kind reads its variant (nine bits) into
  tables of a few rows. Options: (a) the state number over all 64 values
  (the port does what the original does: nothing); the variant narrowed
  to the rows the kind's table has, with the placements of the game as
  evidence, since the original reads past the table otherwise; (b) both
  over their full range, with the original's out-of-table reads modelled.
  Recommended: (a), stated once here so that 28 planners do not ask it
  28 times; each plan names the variant's range and its evidence.
  Assumed: (a).
- **Q-5-10. `Content` as one struct and one trait** (against 4b's state
  trait per module). Options: (a) as §3.7; (b) a state trait per family
  (seven); (c) per module. Recommended: (a); the content's modules are
  leaves and are never ported in layers that must not see each other.
  Assumed: (a).
- **Q-5-11. Two rounds instead of sub-wave interface plans** (§7.3).
  Options: (a) as §7.3; (b) four small interface plans that fix the
  libraries' functions before any group. Recommended: (a): it saves the
  second full reading of five libraries; the cost is that 23 group plans
  wait for five. Assumed: (a).

## 12. Checks

- [x] Stage F's record, the interface plans of 4a (whole), 4b and 4c (the
      sections the brief names), the architecture's sections and the
      snapshot's framework files were read.
- [ ] The C of every function more than one group touches was read:
      **in part.** Read in full: the door builder and the trial kinds;
      two members of the families N-1, N-2, N-4 (one, with the line
      comparison of the pair), N-5, N-6, N-8, N-15, N-16 and one member
      of N-7. Not read in full: `ch/door.c`'s second half, `ch/swit.c`
      outside entry points 6 to 10, the shared enemy AI, the minigame
      shell and the collectibles' registry beyond fourteen functions; the
      members of N-3, N-9 to N-14 (these rest on the survey's shapes, on
      line comparisons and on the mapping's summaries). The rows of §5.2
      marked "owner" say where.
- [x] Every family of §6 has its members, what varies and its form; the
      families the survey lists are all in the table (its fine family 2
      is N-15, 3 is N-4, 4 and 5 are N-3, 6 is in N-16, 7 is N-9; the
      coarse family 3 is N-6).
- [x] The cut covers every mapping target of the content families
      (`groups.py`: 5,359 functions, 166,118 lines, nothing unassigned);
      no group is below 4,500 or above 7,400 lines.
- [x] No type duplicates one that exists: grepped the snapshot's crates
      for `KindState`, `Content`, `Door`, `Switch`, `ItemId`, `RecordId`,
      `Scoreboard`, `ActorId` (none there; `ActorId`, `GameFlag`,
      `AnimationIndex`, `MarkerHandlers` are the earlier plans' and are
      used, not redeclared; the scratch crate's copies are stand-ins).
      Not searched: `mapping/types.toml`.
- [x] References into tables cite O14 (`KindDataRef`, the rows of
      `<Module>Data`); sentinels and closed sets cite O1, O2, O4 (T5,
      T10 to T15, the state number).
- [x] No function body, no formula, no quoted C, no value of initialised
      data. The scratch crate holds bodies only where the borrow
      structure shows; its literals are zeros.
- [x] Decisions have ids and are marked fixed (some under a question);
      rejected forms are in §10; open questions have options and a
      recommendation.
- [x] The declarations compile: `cargo check` in `workers/p5/scratch` is
      clean against the snapshot; `cargo test` runs one test (two blocks
      copied, compared, and their framework views). Stand-ins, not
      compiled against their real types: the two fields of `Actor`
      (`LocalsWorld`), the service traits of `services.rs`, `ActorId`,
      `GameFlag`, `AnimationIndex`; `KindEntry` has no handlers yet
      (Q-5-6); `ActorInfo::data_blocks` is not in the snapshot.
- [ ] Not checked: the counts of §3.1 and §5 against the assembly (they
      are token counts over the decompiled C: a name in a comment or a
      declaration counts, a call through a pointer does not); the
      "named" column of §5.3 (a name's occurrence in a plan, not a
      method); whether every standard hook of §3.3 has a hook's signature
      in 4a's and 4b's plans; whether the harness can load an overlay's
      functions as entries (§9); the 4d planner's names (written at the
      same time).

## The author's answers (2026-11-16)

Answered before the group plans of round 1 (the others follow with the
collected list, `wave4/QUESTIONS_W4_W5.md`):

- **Q-5-1:** accepted. Q-4a-3 is decided as (b) per block (`KindBlock`);
  ported as unit K0 after the oracle trial's eight checks (§3.9), with
  `RawLocal` as the fallback for the data blocks.
- **Q-5-2:** accepted. Kinds are generic over the world; the concrete
  `World` with `Content` lives in `bt_game` (D-27 point 3 reworded at
  the porting).
- **Q-5-3:** accepted. The content reaches the kit and the framework's
  state directly, spawn, resources and frame through `FrameworkWorld`.
- **Q-5-10:** accepted. `Content` as one struct and one trait.
- **Q-5-11:** accepted. Two rounds (§7.3) instead of sub-wave interface
  plans.

Open: Q-5-4 to Q-5-9 (in the collected list).

## Answers applied (2026-11-18)

The catalog `wave4/QUESTIONS_W4_OPUS.md` (the author's answer of
2026-11-18) settles the wave-4 questions that touch wave 5.

**Applied in this plan:** P1-15 (`KindState::option_menu`, §3.2), P1-17
(the home of `KindEntry`, `KindDataRef` and the accessors, §3.2, §3.6,
§3.8, T2, T3; T25 as 4a's neutral accessor, with P3-19), P2-160
(R-motion, §3.2), P2-163 (§5.1's shake row), P2-169 (§5.2's Mumbo pad and
Glowbo rows), P2-167 (§5.3's exploder and appear rows), P1-01 (§9's
runner).

**Applied in the group plans:** 5b-1 `walker.md`, `flyer.md`,
`walker_hit.md` (P2-157, P2-158, P2-159, P2-160, P2-161, P2-163, P2-116,
P1-17, and P2-09's `set_bounce_angle`); 5c-6 `minigame.md`, `sub_game.md`,
`tower_of_tragedy_host.md`, `tournament.md` (P2-162, P2-165, P2-166,
P1-15 with P2-109 and P3-16, P1-01; P2-164 keeps the names); 5a-1
`world_entry_doors.md` (P2-167; P2-163 in the stand-ins).

**For the planners of the later rounds** (each taken as written, R-up):

- P2-166: 4d L4's code chamber keeps the sub game's block inside its
  state (`Embeds<SubGame>`) and calls the sub game's entry points 0, 4,
  5 and 12; `MinigameWorld::mole_training_option_event(at, context,
  index, event)` is declared by 5c-6 and implemented by the mole's
  training (5c-1).
- P2-169: `CoinBoxWorld` (`chfaircoinbox_entrypoint_0` answers the count
  and the target, `_1` is told the van is done; interrupt 0x46 sent by the
  box with its marker: 4d T1 `van.md`), `SkivvyWorld` (three entry points
  of `ch/factoryworkerdirty.c`; interrupt 0x65 sent by the worker with its
  marker: 4d T1 `washing_machine.md`), `MumboPadWorld::spell_target(pad)`
  (5a-2), `GlowboWorld::queue_glowbo_reward()` (5a-5): 4d T2
  `clockwork_kazooie.md`.
- P4-15: the save providers of the collectibles and the minigames
  (`collectibles_save_len`, `_read`, `_write`, `minigames_save_len`,
  `_read`, `_write`, `minigames_global_bytes`: 4d L4 `saves.md`,
  Q-4dL4-19); the jiggy challenge's reads of L4's `WorldTable` (Q-4dL4-21);
  the collectibles' jinjo and jiggy calls as L4 names them (Q-4dL4-22);
  `JollyRogersLagoonWorld`'s `set_up_lagoon_sections` and
  `run_lagoon_section_hook` (4d L7, Q-4dL7-27).
- P2-168: the ten descriptors whose word 15 names the trot walk's entries
  (4d S2, Q-4dS2-6): their owners decide whether the slot is a call, and
  ask for a `PlayerStatesWorld` method if it is.
- P4-18: the word of `chloggo`'s descriptor that the function index names
  after `bsbabykaz` is `chloggo`'s own function.
- P2-18: the messages the wave-4 groups send as raw numbers get the
  sending group's names in stage F's `Message` (P); the wave-5 receivers
  use them.
- P2-79: functions stored as pointers stay `fn` items; the adapter maps
  the addresses.
- P2-53: `DebrisKind` is a newtype that panics at 3 and above; the wave-5
  callers confirm where the value comes from.
- P2-145: `ClimbTarget::offer`'s surface is 1 to 3; the offering actors
  confirm that they pass literals (a data-driven value reopens it, §E's
  O5).
- P1-22 (Q-4dL9-8): the descriptors' marker kinds are checked against 920
  when wave 5 reads them.
- P1-25: the pod's first-advance byte reads 0 (4d L1's DEVIATIONS row "the
  first frame is skipped once"); the eleven wave-5 calls that reach it
  take that row.
- P1-19: the content's `actors::hazards` placeholder stays for wave 5's
  hazards; the gas fog is a core kind.
- P2-116: the hit table's fields are 4d L9's names (`hit_player_response`,
  `hit_player_damage`), with 5b-1's `hit_knock_back`, `hit_reward` and
  `drops_reward` on `CombatWorld`.
- P2-164: 5c-6's `selected_egg` and `egg_count` stay.
- APPLY_DECISIONS #15 (with §E Q-5a1-9 (b), P3-21): a kind that stores a
  timer's expiry hook declares 4b-2's `TimerExpiry` constant with the
  number of `wave4/plans/4b/g2/timers.md` §3's table (2 the dino
  switches, 3 the wasp statue, 4 and 5 the pot of gold's game and bits,
  6 the factory magnet, 7 the factory's spell, 8 the digger boss, 9 the
  waterfall grill: 5a-1 `WATERFALL_GRILL`); `bt_game`'s
  `run_timer_expiry` maps it to the kind's function.

The scratch crate `workers/p5/scratch` (this plan's compiled
declarations) is not changed by the apply run: the group crates
`p5/g5a1`, `g5b1` and `g5c6` carry `option_menu` and the renames; unit K0
ports the declarations from this plan (APPLY_DECISIONS #23, settled: the
scratch crate stays as it is).

## Answers applied (2026-12-12)

Wave 5's catalog `wave5/QUESTIONS_W5.md` (the author's answer of
2026-12-12: all recommendations accepted). This plan's own questions were
answered in wave 4's apply; here only the entries that name this plan.

**Applied in this plan:** P1-07 (§5.2's tannoy row: `TannoyWorld`),
P1-14 (N-10), P1-15 (N-13), P1-16 (N-3), P1-23 and P2-10 (K5 points 8
and 9), P1-24 and P2-01 (§5.2's collectibles row), P2-04 (N-7), P2-05,
P2-06 and P2-07 (K6), P2-25 and P4-01 (§5.1's kit and timer rows).

**Rules of the 5-0 section that live in the group plans** (as planned
there; nothing to change here): P2-02 (dialog callbacks: 4b-4's callback
type), P2-03 (library cuts), P2-08 (O3 views over the owner's field),
P2-09 (narrowed domains with the O5 statement), P2-11 (dead bits and
duplicated tests kept, O1).

The scratch crate `workers/p5/scratch` follows this apply (the brief of
wave 5's apply step): `shared.rs`'s `CollectiblesWorld` carries
`is_spawned`, `collected_state` (P1-24, each with the old name as
`doc(alias)`) and `add_items`'s two forms as aliases (P2-01).
