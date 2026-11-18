# Plan: bt_game_core::subsystems::physics::bounce (from overlays/ch/bounce.c, decomp dd255b2)

Group-wide questions: `combat.md` §11 (this unit: Q-4dL9-4 extended,
Q-4dL9-16 to Q-4dL9-18). Progress note: top of `combat.md`.

## 1. Summary

The bounce: a table of 34 rows (ROM content, two fields of which the
code writes) describes objects that are thrown and bounce: the actor id
to spawn (or a random drop), how many, the start velocity's ranges, the
sound, the damping and option bits. A spawn spreads the objects around
a running angle, gives each a bounce record in data block 2 and marks
the actor as bouncing; an existing actor can be made to bounce itself
(the knock back). Each frame the actor update steps a bouncing actor:
gravity, a sweep against the map or the collision providers (and the
territory's edge), a reflection with damping and a sound on each
contact, rest when slow; a resting spinner turns until its spin is
small; an object that falls 1000 below the floor is stopped or deleted.
Shape: the spawn values, the alternating spin and the rows are a leaf
state of `subsystems::physics` (R-leaf: `Physics::bounce`); the record is
a typed state of data block 2 (R-block); the functions are free
functions generic over the world, reached through `PhysicsWorld`.

## 2. Contract (ids C)

| Id | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `chbounce_entrypoint_0` (4b-1's lifecycle) | w `angle`, `speed_factor` (1.0), `yaw` | – | none | – | none | – | `D_80127188` | – |
| C2 | `_1` (4b-1's lifecycle) | – | – | none | – | none | – | – | empty |
| C3 | `_2` (U1's knock back, 4a g2 `chbaddiesetup_10`, 5b-1's coaster hit; 6 calls) | w `angle` (the C reaches it as the word 7 of the object before it) | – | none | – | none | any float | `D_80127188` word 0 | – |
| C4 | `_3` (U1, `billdrillplate`, `bkcart` ×2, `digger/boss`, coaster hit; 11 calls) | w `yaw` | – | none | – | none | any float | `D_80127188` word 2 | – |
| C5 | `_4` [D: `s32` without a value] | – | – | – | – | – | – | – | no caller: dropped (its body passes the actor's address as the row) |
| C6 | `func_80800078_chbounce` (C9 for rows whose actor id is the random drop) | – (progress flags 0x31, 0x30 set) | `next_unit` (always, first); `level_is_open(0x10)`, `level_is_open(0x12)`; `cheat_active(9)`; `map_has(0x8000)`; `replace_progress_flag(0x31 / 0x30, true)` | none | the drop's actor id | none | the argument is not read | – | – |
| C7 | (part of C9) the record's set-up | w the record (all fields), presentation bit 3, the actor's yaw (+0x48), the follower's +0x1C; rw `spin`, `speed_factor` | `resize_local_data(2, 0x34)`; `next_float_in` (x, y, z ranges; the 0x400 path two more; else one for the yaw unless 0x20); `set`; `set_xz_direction`; `rotate_y`; 4b-2 `follower_mut` | none | – | **the row index keeps seven bits** | – | – | the second copy of the position (back into the actor: the same value) |
| C8 | (part of C9) the loop | rw `angle` | per object: `actor_of_marker(first)` for the first when given; else `spawn_at_point(actor id or C6's, position, 0)` (4a g2: its stop on the position's conversion) | 4a's | – | none | – | – | – |
| C9 | `func_80800190_chbounce` (C10, C11, C12) | r the row; rw as C7, C8 | C8, C7 | as C8 | the last object's actor (none if its spawn failed) | none | **row 0 to 33** (O5; G15) | – | – |
| C10 | `_5` [D: declared `void`; the result register is C9's, which `bkcart` reads] (U1 knock back: knock back + 5 or + 10; coaster hit: + 15; `billdrillplate`, `bkcart`, `mrsicecube`; 10 calls) | w the row's `angle`; then C9 with the actor's marker as the first | C9 | as C9 | – | none | as C9; the actor has a marker | the row's word at +0x20 | – |
| C11 | `_6` (4a g2 `chbaddiesetup_9`, `_10`; 3 calls) | – | C9 without a first | as C9 | – | none | as C9 | – | the result (none: `void`) |
| C12 | `_7` (`core2/1EA9160` ×5, `bkcart` ×3, `su/mole`; 10 calls) | w the row's actor id; the last object's record (sound, pitch, volume) for seven actor ids | C9; `block_mut(actor, 2)` | as C9 | – | none | actor ids: literals and `1EA9160`'s argument (data-driven) | the row's halfword at +0x02 | – |
| C13 | `func_808007B8_chbounce` (C14) | r the record's flags (0x80), territory group and volume; w territory volume; rw the two positions; w normal | `territory_volume_at`; `subtract`, `normalize`; `markers::radius`; map: `map_sweep_hit(.., 3, filter)` then `map_segment_hit(filter)`; else `prop_flag`, `replace_prop_flag(false)`, 4b-2 `sweep_hit`, `replace_prop_flag(saved)`, `segment_hit`; `add_assign` on a segment hit | none | `true` on any hit, and when the territory test fails | none | – | the actor's filter word +0x14 | – |
| C14 | `_8` [D: `func_80104580` without an argument: the first register is the actor] (4a g1's actor update, when `bounces`; one more caller) | rw the record; w the actor's position and yaw | `invalidate_floor`; `frame_time`; C13; `dot`, `scale_assign`, `subtract`, `length`, `set_length`; the sound: `remap_clamped`, `set_default_pitch`, `set_default_volume`, `set_default_sound`, `channel_pool::play(3, territory bit 0, position, land sound)`; `set_prop_flag`; `follower_mut`; `abs_f32`; C17; `floor_level`; `send_message(FELL_OUT)`; `mark_for_deletion` | **the volume's conversion** (`volume × factor` to `i32`; the factor is at most 1: not reachable) | – | **`bounce_count` wraps at 16 bits** | states 1 and 2; others do nothing | – | – |
| C15 | `_9` (`boggy`; one more) | – | `block_mut(actor, 2)` | none | the velocity's address | none | an actor with the block; none: the original reads through null (G16) | the pointer to the record's +0x0C | – |
| C16 | `_10` (4c g4's player contact; one more) | r the record's `ready` | as C15 | none | 0/1 | none | as C15 | – | – |
| C17 | `func_80800F74_chbounce` (C14) | w presentation bit 3 (cleared) | `resize_local_data(2, 0)` | none | – | none | – | – | the second pointer |

**Exceptions.** O6: C15 returns a reference into the record: the port's
`bounce_velocity_mut` returns `&mut Vec3` borrowed from the world (the
caller writes one component at once). O7: C7 stores in the original's
order (the bit before the record; the record field by field as §6).

**[D] forms.** C10's result is C9's (the tail call leaves it in the
register; `bkcart` uses it): the port returns it. C14's first callee
takes the actor from the register. C5 is dropped: no caller in the game,
and its body would index the rows with an address.

**G rows.**

- **G15.** C9 with a row of 34 or more reads past the table (O5,
  sources: literals; U1's knock back + 5 or + 10 and the coaster's + 15
  with a knock back of 0 to 7 (5 to 22); the deferred spawn's id: U1's
  reward, two bits, and 4a g2's other pushers: data-driven). Panic
  "bounce: no row {row}" (DEVIATIONS row).
- **G16.** C15 and C16 on an actor without a bounce block, and C12 when
  the last spawn failed: the original reads through null. Panics
  "bounce: actor without a bounce record" and "bounce: no actor
  spawned" (DEVIATIONS rows; glitch candidate for C12: a full actor
  array).
- **G17.** The speed factor has no writer but C1 and C9's reset (both
  1.0): C7's other branch (the velocity scaled by the factor from the
  row's x and z bases) is unreachable; kept, as the state is the
  original's.

## 3. State (ids T)

`Physics::bounce: BounceSpawner` (R-leaf, demand on 4b-2,
Q-4dL9-16): the three spawn values (`D_80127188`, core bss), the
alternating spin (`D_808014A8`, a variable of the overlay's data: its
start value is ROM content the loader sets), the 34 rows
(`D_80800FE0`: ROM content whose `angle` and `actor_id` the code
writes, so state with a loaded start), and the landing sound
(`D_808014AC`, a reference, O14). Per actor: data block 2 (`Bounce`),
presentation bit 3 (stage F's `bounces`), the yaw, the follower's
+0x1C.

## 4. Types (ids T)

```rust
/// T21 [fixed; R-leaf: `Physics::bounce`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BounceSpawner {
    /// `D_80127188` word 0: the running angle the next object is turned by.
    pub angle: f32,
    /// Word 1: the factor of C7's unreachable branch (G17).
    pub speed_factor: f32,
    /// Word 2: the yaw of a thrown object (`THROWN`).
    pub yaw: f32,
    /// `D_808014A8`: the spin, negated at each spawn.
    pub spin: f32,
    /// `D_80800FE0`: the 34 rows (loaded; `angle`, `actor_id` written).
    pub rows: Vec<BounceRow>,
    /// `D_808014AC`: the sound script of a landing (O14).
    pub land_sound: SoundScriptRef,
}

/// T26 [fixed]. A row, 0x24 bytes. The halfword +0x1A is not a field (O10).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BounceRow {
    pub flags: BounceFlags,   // +0x00
    pub actor_id: ActorId,    // +0x02 (`RANDOM_DROP` draws one)
    pub count: i16,           // +0x04
    pub sound: i16,           // +0x06 (0: none)
    pub pitch: f32,           // +0x08
    pub volume: i16,          // +0x0C
    pub x_base: i16, pub x_range: i16,   // +0x0E, +0x10
    pub y_base: i16, pub y_range: i16,   // +0x12, +0x14
    pub z_base: i16, pub z_range: i16,   // +0x16, +0x18
    pub damping: f32,         // +0x1C
    pub angle: f32,           // +0x20 (the fixed yaw; C10 writes it)
}

/// T27 [fixed, O2 second form: the code tests single bits; names (P)].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BounceFlags(pub u16);
impl BounceFlags {
    pub const SPINS: u16 = 0x2;          // a resting object turns
    pub const FLAT: u16 = 0x4;           // the contact normal is straight up (also with FOLLOWS_PATH)
    pub const AGAINST_MAP: u16 = 0x8;    // the map, else the collision providers
    pub const MARKS_PROP: u16 = 0x10;    // the prop flag at rest
    pub const FIXED_YAW: u16 = 0x20;     // the row's angle, else a random yaw
    pub const GRACE: u16 = 0x40;         // no contact before 1.2 s
    pub const IN_TERRITORY: u16 = 0x80;  // bounces back at the territory's edge
    pub const HEAVY: u16 = 0x100;        // gravity 4000
    pub const FOLLOWS_PATH: u16 = 0x200; // the follower's height; lands below the start speed
    pub const THROWN: u16 = 0x400;       // the velocity from `yaw`
    pub const LIGHT: u16 = 0x800;        // gravity 750
    pub const FADING_SOUND: u16 = 0x2000;// the sound fades over four contacts
    pub fn has(self, bits: u16) -> bool;
}

/// T28 [fixed, O2 second form: three bits, the code tests 1 and 2].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BounceStage(pub u8);
impl BounceStage {
    pub const FLYING: BounceStage = BounceStage(1);
    pub const RESTING: BounceStage = BounceStage(2);
}

/// T29 [fixed]. Data block 2, 0x34 bytes (R-block).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bounce {
    pub position: Vec3,      // +0x00
    pub velocity: Vec3,      // +0x0C
    pub yaw: f32,            // +0x18
    pub spin: f32,           // +0x1C
    pub age: f32,            // +0x20
    /// +0x24 bit 7 [O1: stored 0/1, tested]: the object may be picked up.
    pub ready: bool,
    /// +0x24 bits 6..0: the row.
    pub row: u8,
    /// +0x26 bits 15..13.
    pub stage: BounceStage,
    pub sound: i16,          // +0x28
    pub volume: i16,         // +0x2A
    pub pitch: f32,          // +0x2C
    pub bounce_count: i16,   // +0x30
    pub flags: BounceFlags,  // +0x32 (the row's, copied)
}
impl KindState for Bounce {}

pub const ROW_COUNT: usize = 34;
/// C6's actor ids (P): the row's "draw a drop", and the two drops.
pub const RANDOM_DROP: ActorId = ActorId(0x229);
pub const LEVEL_10_DROP: ActorId = ActorId(0x197);
pub const LEVEL_12_DROP: ActorId = ActorId(0x196);
```

Not fields (O10): +0x25 (the spawn sets both parts, no code reads it:
the adapter writes the spawn's value); +0x26 bits 12..0 (no writer, no
reader). Catalogue: `BounceSpawner`, `BounceRow`, `BounceFlags`,
`BounceStage`, `Bounce`.

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `chbounce_entrypoint_0` | `BounceSpawner::reset(&mut self)`; `PhysicsWorld::init_bounce` calls it | ported | C1 | fixed |
| F2 | `_1` | `PhysicsWorld::free_bounce` (empty) | ported | C2 | fixed |
| F3 | `_2` | `BounceSpawner::set_angle`; `PhysicsWorld::set_bounce_angle(angle: f32)` | ported | C3 | fixed (Q-4dL9-4) |
| F4 | `_3` | `BounceSpawner::set_yaw`; `PhysicsWorld::set_bounce_yaw(yaw: f32)` | ported | C4 | fixed |
| F5 | `_4` | – | dropped (no caller) | C5 | fixed |
| F6 | `func_80800078_chbounce` | `fn pick_drop<W: BounceEnv>(world) -> ActorId` | ported | C6 | fixed |
| F7 | `func_80800190_chbounce` | `fn spawn<W: BounceEnv>(world, row: usize, position: &Vec3, first: Option<MarkerId>) -> Option<ActorIndex>`; helper `fn start_record<W>(world, actor, row: usize)` (C7) | ported, split (the record's set-up from the loop) | C9 | fixed |
| F8 | `_5` | `start_bounce<W: BounceEnv>(world, row: usize, actor: ActorIndex) -> Option<ActorIndex>`; `PhysicsWorld::start_bounce` | ported [D] | C10 | fixed |
| F9 | `_6` | `spawn_bounce<W: BounceEnv>(world, row: usize, position: &Vec3)`; `PhysicsWorld::spawn_bounce` | ported | C11 | fixed |
| F10 | `_7` | `spawn_bounce_as<W: BounceEnv>(world, row: usize, position: &Vec3, actor_id: ActorId) -> Option<ActorIndex>`; `PhysicsWorld::spawn_bounce_as` | ported | C12 | fixed |
| F11 | `func_808007B8_chbounce` | `fn sweep<W: BounceEnv>(world, actor, from: &mut Vec3, to: &mut Vec3, normal: &mut Vec3, against_map: bool) -> bool` | ported | C13 | fixed |
| F12 | `_8` | `update_bounce<W: BounceEnv>(world, actor)`; `PhysicsWorld::update_bounce` (4a g1's update calls it); helpers `fly`, `rest`, `bounce_off` | ported, split (one helper per stage; the contact's reflection, sound and rest) | C14 | fixed |
| F13 | `_9` | `bounce_velocity_mut<W: ActorWorld>(world, actor) -> &mut Vec3`; `PhysicsWorld::bounce_velocity_mut` | ported | C15 | fixed |
| F14 | `_10` | `bounce_is_fresh<W: ActorWorld>(world, actor) -> bool`; `PhysicsWorld::bounce_is_fresh` (the interface's `bounce_is_settled`, Q-4dL9-4) | ported | C16 | fixed |
| F15 | `func_80800F74_chbounce` | `fn stop_bounce<W: ActorWorld>(world, actor)` | ported | C17 | fixed |
| F16 | – | `fn bounce_sound_of(actor_id: ActorId) -> Option<(i16, f32, i16)>` | helper of F10 (the switch on seven ids: sound, pitch, volume, literals of the code) | C12 | preferred |

Counts: 15 originals; 14 planned (13 items plus F2's trait method),
merged 0, split 2 (F7, F12), deferred 0, dropped 1 (F5).

```rust
pub trait BounceEnv: ActorWorld + PhysicsState + PhysicsWorld + PathWorld + ManagerWorld
    + ManagerState + ProgressWorld + CheatWorld + CollisionWorld + MapQueryWorld
    + SoundWorld + EngineWorld + PopulationWorld + ModelWorld {}
/// F8. The actor bounces as the row says (the row's yaw first set to the
/// actor's); the row's further objects are spawned at its position.
#[doc(alias = "chbounce_entrypoint_5")]
pub fn start_bounce<W: BounceEnv>(world: &mut W, row: usize, actor: ActorIndex) -> Option<ActorIndex>;
/// F12. A frame of a bouncing actor.
#[doc(alias = "chbounce_entrypoint_8")]
pub fn update_bounce<W: BounceEnv>(world: &mut W, actor: ActorIndex);
```

R-up on `PhysicsWorld` (F16 of the interface): `set_bounce_angle`,
`set_bounce_yaw`, `start_bounce`, `spawn_bounce`, `spawn_bounce_as`,
`update_bounce`, `bounce_velocity_mut`, `bounce_is_fresh` (replacing
`bounce_is_settled`).

## 6. The cut

One file `subsystems/physics/bounce.rs`. F7's record set-up (C7) in the
original's order: block, bit, row, stage, the +0x25 parts (the adapter's),
sound, pitch, volume, position, the velocity (factor branch or the three
draws), `THROWN` or the spin and yaw, age, `ready`, flags, the follower.
F12: `update_bounce` takes the time and the record; `fly` (stage 1:
age, the step, the contact test), `bounce_off` (the reflection, the
count, the sound, damping, the cap of 800, rest, the follower),
`rest` (stage 2: the spin and the stop); the fall check at the end. The
record is copied out of block 2 and stored back around each call that
reaches the world (R-local's exception), and stored before C17 frees it.

## 7. Idioms

- The rows as `Vec<BounceRow>` indexed by `usize`; a row past it panics
  (G15).
- The yaw's wrap: the two `while` loops as the original (repeated
  subtraction, not a remainder: the rounding differs).
- C13's territory group and volume through 4a's views
  (`TerritoryFlags::group`, `territory_volume`, `set_territory_volume`;
  the owner's names, 4a g3).
- `against_map` is the row's flag bit 0x8 [O1: tested only].

## 8. Names (ids N)

| Id | Original | Name |
|---|---|---|
| N35 | `D_80127188` words 0, 1, 2; `D_808014A8` | `angle`, `speed_factor`, `yaw`; `spin` |
| N36 | entries 2, 3, 5, 6, 7, 8, 9, 10 | `set_bounce_angle`, `set_bounce_yaw` (5b-1's), `start_bounce` (5b-1's), `spawn_bounce`, `spawn_bounce_as`, `update_bounce`, `bounce_velocity_mut`, `bounce_is_fresh` |
| N37 | `BB`, `BounceLocal`; `flag80`, `index`, `state` | `Bounce`; `ready`, `row`, `stage` |
| N38 | `BE`, `BounceEntry_*`; `unk_8`, `unk_C` | `BounceRow`; `pitch`, `volume` (they feed the default pitch and volume) |
| N39 | the flag bits | `BounceFlags` (P, Q-4dL9-7's way) |
| N40 | 0x229, 0x197, 0x196 | `RANDOM_DROP`, `LEVEL_10_DROP`, `LEVEL_12_DROP` (P) |
| N41 | message 0x4D | 5b-1's `FELL_OUT` |

## 9. For the specification and the adapter

- **State:** `D_80127188` (3 floats), `D_808014A8`, `D_80800FE0` (34
  rows) as `[[state]]` of the overlay `chbounce` (below);
  `D_808014AC` as `[[rom]]`; the actor array (position, yaw, presentation
  bit 3, territory word, the filter +0x14, data block 2), the marker
  (radius, prop flag), the follower.
- **Raw values:** row 0 to 33 (34 as G15's case); counts 0, 1, 3; the
  record's stage 0 to 7; `ready` set and clear; flags each bit; the
  territory group 0 and others, volume −1 answers.
- **Thresholds:** age exactly 1.2; speed exactly 800, 200, 10; normal y
  exactly 0.75; |spin| exactly 0.1; the yaw exactly 360 and 0; the y
  exactly 1000 below the floor; the `FOLLOWS_PATH` speed bound.
- **How the rows and the spawner are set (§4 has no "state whose start
  is ROM"):** `D_80127188`, `D_808014A8` and `D_80800FE0` are
  `[[state]]`; the rows a block with the `BounceRow` layout and `count
  = 34`, each field with a `range` from the rows' domain (flags any
  `u16`, count 0 to 3, the bases and ranges any `i16`, the floats
  bounded) and `special` values for the flag bits; the ROM's start
  values are not needed (every case sets the words). `D_808014AC` is
  `[[rom]]` (read only).
- **Random draws:** the spawn draws per object and per axis, so the rng
  runs for real (`allow` of `next_unit`, `next_int_in`,
  `next_float_in`) with its four seed words as `[[state]]`.
- **Stubs:** the progress flag's replacement (`random_bool`: the old
  value), `level_is_open` and `cheat_active` and `map_has`
  (`random_bool`), `spawn_at_point` (`returns = "ptr"`, `object = {
  type = "Actor*", nullable = true }`), the sweeps (`random_bool`, the
  normal `{ out = "f32[3]" }`, the end point `{ inout = "f32[3]" }`),
  `territory_volume_at` (`random`, hand-built cases for −1), the
  follower (`object = { type = "Follower*", nullable = true }`, the
  float at +0x1C), the sound calls (logged), `send_message(FELL_OUT)`
  (logged), `floor_level` (`random`), `frame_time` (`random`).
- **Objects:** the actor as `Actor*` (position, yaw, presentation bit
  3, the territory word, the filter word +0x14), its data block 2 as a
  `Bounce` layout (0x34 bytes, +0x25 and +0x26's low bits random), the
  marker (radius, prop flag) as `Marker*`.
- **O9:** none reachable (C14's conversion has a factor at most 1).
- **G cases:** G15, G16 as `harness::undefined`.

## 10. Considered and rejected

- **The rows as ROM content only (`[[rom]]` read-only):** C10 and C12
  write two of their fields; they are state with a loaded start (5-0
  K6).
- **`bounce_is_settled` kept:** the answer is the opposite of its name.
- **A remainder for the yaw's wrap:** differs in rounding (§7).
- **F5 ported as a panic:** it has no caller; nothing to reproduce.
- **The drop choice in `collectibles::drops` (the rust note):** no such
  module is planned; F6 stays private to the spawn, its only caller.
- **`Option<Bounce>` as an actor component and a `BounceSettings`
  resource (the rust note):** the record is the kind's data block 2
  (R-block), and the settings are the spawner's state (`Physics::bounce`,
  Q-4dL9-16).

The mapping's entry of `ch/bounce.c` (read in full 2026-11-17),
answered: the open question (the spawn's velocity formula) is answered
by its asm review and by C9 (F7, ported from the assembly: the rows'
ranges, the even spread by the running angle, `THROWN`, `FIXED_YAW`,
`FOLLOWS_PATH`, the random drop); the review's "the last spawned actor
is returned" is F7's result; the one-shot speed factor reset to 1.0 is
`speed_factor` (G17).

## 11. Open questions

- **Q-4dL9-16 (demand on 4b-2: `Physics::bounce`).** The leaf state
  `BounceSpawner` (T21) as a field of `Physics`, the accessors through
  `PhysicsState` (4b §3.1).
  **Answered (2026-11-18, P4-05):** demand accepted; 4b-2 adds `Physics::bounce: BounceSpawner`.
- **Q-4dL9-17 (against L8's name of the follower's +0x1C).** The bounce
  writes the start height into the follower's float +0x1C and reads it
  back as the height after each contact (`FOLLOWS_PATH` rows); L8 named
  it `animation_duration`. Options: (a) the bounce uses the field under
  L8's name and says so (5-0 §4.1's rule for actor floats); (b) a second
  view. Recommended (a).
  **Answered (2026-11-18, P2-144):** (a): the bounce uses L8's name `animation_duration` and says so.
- **Q-4dL9-18 (demand on stage F / 4a g1).** `PresentationFlags::set_bounces(bool)`
  (the spawn sets bit 3, C17 clears it); stage F has only the view.
  **Answered (2026-11-18, P4-02):** demand accepted; stage F's tail adds the setter.
- Q-4dL9-4 (in `combat.md`) carries the renames of entries 2, 3, 5, 10.

## 12. Checks

- [x] The C of the 15 functions read in full; each once in §5.
- [x] Stop points: C14's conversion (not reachable); 4a's spawn.
- [x] Wraps: the row in seven bits; the count at 16 bits.
- [x] Thresholds with specials.
- [x] No table pointers: rows by index; C15's pointer as `&mut`.
- [x] Closed sets: O2 `BounceFlags`, `BounceStage`; O1 `ready`.
- [x] No duplicate type (grep `Bounce`, `BounceRow`, `BounceFlags`).
- [x] One representation.
- [x] Long function split (F7, F12).
- [x] No repeated block (C10 to C12 differ in what they set).
- [x] Names.
- [x] No initialised data.
- [x] No body or quoted C.
- [x] Ids, rejected forms.
- [x] Questions.
- [x] Declarations compiled: `workers/p4d/l9/src/subsystems/physics/bounce.rs` (`cargo check` clean, no warnings, against stand-ins in `standins.rs`).
- Not checked: the deferred spawn's ids of 4a g2's other pushers (G15's
  sources); `mrsicecube`'s row argument.
