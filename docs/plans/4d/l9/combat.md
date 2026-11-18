# Plan: bt_game_core::subsystems::combat and ::combat::hit_table (from core2/1EE27C0.c (six functions), overlays/gl/hittableDll.c, decomp dd255b2)

> **PROGRESS NOTE of group L9 (keep current; a resumed run starts here)**
>
> - **Cut into units:** U1 `combat.md` (combat 6 + hit_table 13 = 19),
>   U2 `homing.md` (9), U3 `freeze_block.md` (ch/freezy 11 + su/freezy 8),
>   U4 `freeze_chunks.md` (ch/newfreezy 18), U5 `bounce.md` (15),
>   U6 `deflect.md` (14), U7 `water_current.md` (8), U8 `gas_fog.md` (6).
> - **Done:** briefs; QUESTIONS_W4_W5 whole; 4d INTERFACE 1-345, 750-1209,
>   1480-2747 (and greps); 4a INTERFACE greps and 400-430, 560-620,
>   740-780, 1095-1171; 4a g3 `damage_targets.md`, `search_links.md`
>   1-185, kit stand-ins; 4b INTERFACE 3.1-3.4, 13; 4b g2 `physics.md`,
>   `physics_steps.md` 1-120, `collision_volumes.md` rows; 4b g1
>   `spatial_grid.md` filter rows; 4c g4/g6 rows on T22/T24; 5b-1
>   `walker.md` 0.x, `walker_hit.md` 5-10; 5-0 INTERFACE 149-803; stage F
>   record 2-4, 8-11; PORTING_GUIDE 3, 6.1-6.8, 7, 8; ARCHITECTURE 4.3,
>   4.6, 4.12, 4.14, 4.19, 4.20, decision log; VERIFICATION 3 (state,
>   stubs, objects, callbacks, outcomes, B-7), 4 in full (second pass,
>   2026-11-17); REVIEW_CRITERIA 4, 5; RULES ids cited. C of all ten TU
>   parts read in full; callers of every entry point read where the
>   domain matters. **Mapping entries** (summary, evidence, rust_notes,
>   open_questions, asm_review, asm_review_note) of all ten TU parts read
>   in full (second pass, 2026-11-17, from `mapping/core.toml` and
>   `overlays.toml`).
> - **Second pass (2026-11-17, coordinator's follow-up):** every §9
>   rewritten against VERIFICATION §4 (stub values as number, `random`
>   or `random_bool` with hand-built cases for other values; several
>   draws through the real rng with its seed words as state; objects and
>   layouts for actors, records, cubes, triangles, models; `{ out }` /
>   `{ inout }` arguments; function addresses through
>   `call.address_of`; ROM-started written tables as `[[state]]`
>   blocks); every mapping open question, rust note and asm review
>   answered in §10/§11 of its unit. No declaration changed; no new
>   question.
> - **Written:** all eight plans U1 to U8; §11 holds Q-4dL9-1 to 26
>   (10, 11 by reference to `homing.md`). **Scratch crate:**
>   `workers/p4d/l9`.
> - **Declarations:** `workers/p4d/l9/src` (one module per unit,
>   `standins.rs` for the other owners' items); `cargo check` clean, no
>   warnings (2026-11-17); ticked in all eight plans.
> - **State:** the group's scope is done; the final answer is given.
>   Nothing is next unless the author's review asks for changes.
> - **Answers applied (2026-11-18):** Q-4dL9-1 to Q-4dL9-26 in every
>   plan's §11 (catalog `QUESTIONS_W4_OPUS.md`); body changes: C3's
>   drop search through 4b's `SpatialWorld::nearest_prop` (P2-141,
>   against the planner; the old form in §10), G1's domain (P1-22: no
>   marker kind of 920 or more). Open: none.

Group-wide questions are in §11 of this file (Q-4dL9-1 to Q-4dL9-9);
the other units refer to them.

## 1. Summary

`subsystems::combat` is the hit's last step: three tables of marker
handlers that about 180 kinds name, the hook that applies a matched hit
to an actor (one of three health counters, a knock back through the
bounce, burn, freeze and spark reactions, the counters' refill and a
reward drop when the last counter runs out), the drop chance by level,
and a filter for the drop's prop search. `combat::hit_table` is the
table those hits come from: one row per hittable marker kind (ROM
content), 32 columns, each a rule on the attacker; the first rule that
holds gives the hit, a packed halfword of six fields. Shape: the table,
its rules and the kind-to-row index are the state `HitTable` (a field of
the root state `Combat`, S-L9-1); the field reads are methods on it; the
functions that call the world (match, resolve, apply) are free functions
generic over the world, reached from outside through `CombatWorld`.

## 2. Contract (ids C)

| Id | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_80108ED0`, `func_80108EDC`, `func_80108EE8` (no caller: stored as the handlers getter of about 180 descriptors and markers) | – | – | none | the table's address | none | – | the table's address from the `HandlersRef` | – |
| C2 | `func_80108EF4` (a prop filter, set by C3 through `func_800EB860`) | r the node prop's id (+0x08) | – | none | the second argument is ignored | none | any prop | the filter as a callback (I19) | – |
| C3 | `func_80108F08` (only through handler tables: C1's first two, 4a's `D_80124580`, `ch/swit`'s) | r victim's actor (kind flags, `health` +0x5C, position, lifecycle bit 25, ids, territory bit 0), victim marker `points` (+0x04), attacker marker kind (+0x24) and slot (+0x1A); w `health[counter]` | `actor_of_marker`; the hit's fields (C9, run for real); `actor_info`; 4c `can_attack`, `attack_counts`; `KindFlags::has`; `prop_position_f32`, `yaw_between_points`; bounce `set_bounce_yaw`, `set_bounce_angle`, `start_bounce` (U5); 4b `spawn_hit_sparks`; L5 `set_on_fire`; `prop_position`; `freeze` (U3); 4a `yaw_to_player`; `IntVec3::from` (float to int); `ModelPoints::get`; 4b-1 `set_prop_filter(C2)`; 4b's `SpatialWorld::nearest_prop(position, kind, radius)` (the prop's position read from the prop; Q-4dL9-5, P2-141); `markers::radius`; 4a `DeferredCalls::push`; `clear_prop_filter`; 4a `dispatch_contact`; sfx `set_default_sound`; `channel_pool::play`; kit `joy::rumble` | **the position's conversion to whole units** (O9 input: a position of 2^31 or more, reached only by a counter-2 death with a reward and `drops_reward`); **the radius times 4's conversion** (same path, a radius of 2^29 or more). Both after the health store, the bounce calls, the reactions and the refill (C3-a) | `health` bytes; the counter as the table gives it (0 to 3) | none (the loss is at most the byte) | victim and attacker any marker with an actor; attacker `None` panics (Q-5b1-14: only `func_80109C20`, no caller) | `health` as 3 bytes of the actor; the deferred call's words | the drop's float words |
| C4 | `func_8010A430` [D] (C3; 5b-1's two hit handlers) | r `WorldManager::level` | 4a `kind_has(0x8000)`; `Rng::chance` (one draw for the eleven levels with a chance) | none | – | none | level any byte; 0x0F to 0x1A have a chance, the rest `true` | – | – |
| C5 | `_glhittableDll_entrypoint_0` (4b-1 `world::manager`'s lifecycle at map load) | r rows; w the whole row index | – | none | – | none | – | the row index as 920 halfwords (−1 for none) | – |
| C6 | `_glhittableDll_entrypoint_4` [D: K&R] (U3, 4c g4) | r row index, rows, rule values | per column with a cell: the column's rule (C10) on (attacker, target), in column order, until one holds | none | – | none | target kind 0 to 1023 (10 bits): ≥ 920 panics (G1) | – | – |
| C7 | `_1` [D: K&R], `_3` (collision area hits, `ch/laundry`, `su/egg`, 4c g4) | – | `_1`: C6; then 4a `dispatch_hit(target, attacker, hit)`, `dispatch_hit(attacker, target, hit)` | none | the result 0/1 | none | – | – | – |
| C8 | `_2` | – | – | none | – | none | any word | – | – |
| C9 | `_5` to `_10` (C3, 4c g4, `su/egg`, 5b-1) | r the row's default and the cell | – | none | each field as the two halfwords' OR gives it | none | a cell; a sentinel panics (G2) | – | – |
| C10 | `func_80800444`, `func_808004D8` (only through the rule table, C6) | r marker kind, slot | 4c `attack_on(slot, target)` [D: the target is passed in the second register]; `_4444`: `has_transformation_in(slot, mask)` | none | the kind as it is | none | attacker any marker or none | – | – |
| C11 | `func_800D8F40` (moved from 4b-2, Q-4b2-16) | – | – | none | – | none | – | the address of the row index | – |

**Exceptions.** O6: none; every result is returned. O7: C3-a, the
health store comes before the knock back and the reactions, and the
refill of the counter before the drop's conversions; the helpers of §6
keep that order (each step stores before the next step starts). O9:
C3's two conversions stop with a position or radius out of the `i32`
range on the drop path; the specification gives one case each (§9).

**[D] forms.** `func_8010A430` is K&R and passes its argument on to
`kind_has` as the actor (the port takes `ActorIndex`). Entry points 1
and 4 are K&R: 1 calls 4 without arguments, so 4 sees 1's two registers
(attacker, target), which the port passes explicitly. `func_80800444`
and `func_808004D8` call `func_800F52B8` with one argument; the second
register still holds the rule's second argument, the target (to be
confirmed in the assembly by the porter; the port passes the target).

**G rows.** G1: a target marker kind of 920 or more reads past the row
index (into what follows it in the original): panic "hit table: no row
index for marker kind K"; glitch candidate (a marker kind is ten bits;
the case checks found none: the descriptors' marker kinds take 398
values, all below 920; Q-4dL9-8, P1-22). G2: a field read with `NO_ROW` or
`NO_RULE` indexes row 0xFFFF, past the table: panic "hit table: field
of a match without a cell"; every caller reads fields only of a cell
(the hit hooks get cells; 4c g4 tests `is_cell` first). G3: a hit whose
counter is 3 reads and writes the byte after `health` (the actor's
`loop_sound`, +0x5F): panic "combat: health counter 3"; unreachable with
the supported ROM (the table walked: no matchable cell has counter 3;
`workers/p4d/l9/tools/hitcells.py`). G4 (reproduced, category G): the
counter-0 rule turns a damage of 0 or less into 1, but the field is
unsigned, so only 0 reaches it; faithful dead code for "less".

## 3. State (ids T)

| Id | Original | Class | Rust |
|---|---|---|---|
| T1 | `D_8012C030` (920 halfwords, built by C5) | game state | `HitTable::row_of_kind: Box<[Option<u8>; MARKER_KIND_COUNT]>` [O4: one test, `== -1`] |
| T2 | `D_80800530` (153 rows of 0x44 bytes) | initialised data | ROM content: `HitTable::rows: Vec<HitRow>` (T5), read once by the ROM loader of `bt_game` (R-1.10, R-4.8; D-18's second sentence: one module reads it, so a field) |
| T3 | `D_80802DD4` (32 pairs of a function and a value) | initialised data naming functions | the functions: `RuleTest::of_column` (R-hook: the column's test is code, taken from the C that defines the table); the values: ROM content `HitTable::rule_values: [i32; 32]` |
| T4 | `D_801245D0`, `D_801245E4`, `D_801245F8` | initialised data naming functions | three `MarkerHandlers<W>` values (R-hook; Q-4d-8 (a)) |
| – | the drop's locals (`unk_5`, the bone point) | scratch | locals |

Combat's root module has no state of its own besides T1 to T3; the
root's state struct is declared here (S-L9-1, demand on 4a-3 in
Q-4dL9-2).

## 4. Types (ids T)

```rust
/// S-L9-1 [fixed: R-leaf; demand Q-4dL9-2]. The state of `subsystems::combat`.
pub struct Combat {
    pub hit_table: HitTable,
}
/// S-L9-1. Accessors (4b §3.1 point 2).
pub trait CombatState {
    fn combat(&self) -> &Combat;
    fn combat_mut(&mut self) -> &mut Combat;
}

/// T5 [fixed]. The number of marker kinds the row index covers (C5's loop).
pub const MARKER_KIND_COUNT: usize = 0x398;
/// T5 [fixed]. Rules per row (C6's loop).
pub const HIT_RULES: usize = 32;

/// T6 [fixed]. The hit table (R-leaf: `Combat::hit_table`).
pub struct HitTable {
    /// T1. The row of each marker kind; `None` where no row names it.
    #[doc(alias = "D_8012C030")] #[doc(alias = "func_800D8F40")]
    pub row_of_kind: Box<[Option<u8>; MARKER_KIND_COUNT]>,
    /// T2 (ROM content).
    #[doc(alias = "D_80800530")]
    pub rows: Vec<HitRow>,
    /// T3's values (ROM content): what each column's test must answer.
    pub rule_values: [i32; HIT_RULES],
}

/// T7 [fixed]. One row, 0x44 bytes: the marker kind it serves, the
/// default cell OR-ed into every cell, the 32 cells.
pub struct HitRow { pub marker_kind: u16, pub default: HitCell, pub cells: [HitCell; HIT_RULES] }

/// T8 [fixed, O3: one halfword, six fields read through views]. A cell.
/// Bits 15..12 `player_response`, 11..10 `health_counter`, 9..7
/// `knock_back`, 6..5 `player_damage`, 4..2 `damage`, 1..0 `reward`.
pub struct HitCell(pub u16);
impl HitCell {
    pub fn is_empty(self) -> bool;          // the word is 0: the column has no hit
    pub fn player_response(self) -> i32;
    pub fn health_counter(self) -> i32;
    pub fn knock_back(self) -> i32;
    pub fn player_damage(self) -> i32;
    pub fn damage(self) -> i32;
    pub fn reward(self) -> i32;
}
impl core::ops::BitOr for HitCell { type Output = HitCell; }

/// T9 [fixed, R-hook]. The two tests a column can make on the attacker.
pub enum RuleTest {
    /// `func_80800444`: the attacker marker's kind (−1 for none or for a player who cannot hit).
    AttackerKind,
    /// `func_808004D8`: the attacking player's attack kind (6 for none, 0 for a non-player).
    AttackKind,
}
impl RuleTest { pub fn of_column(column: usize) -> RuleTest; }

/// T24 [fixed, interface; refined here]. `HitMatch` with the row and column views.
impl HitMatch {
    pub fn row(self) -> usize;              // the high halfword
    pub fn column(self) -> usize;           // the low halfword
    pub fn cell(row: usize, column: usize) -> HitMatch;
}

/// T10 [fixed, Q-4d-8 (a)]. The three handler tables' registry numbers (4a-3 gives the values).
impl HandlersRef {
    pub const DAMAGEABLE: HandlersRef;          // D_801245D0
    pub const DAMAGEABLE_ASKING: HandlersRef;   // D_801245E4
    pub const CONTACT_ONLY: HandlersRef;        // D_801245F8
}

/// T11 [preferred]. Kind flags C3 tests (4a's `KindFlag`; names provisional, Q-4dL9-7).
impl KindFlag {
    pub const PLAIN_LOSS: KindFlag;          // 0x80000020: the damage is the loss, else 100 over it
    pub const SPARKS_ON_COUNTER_2: KindFlag; // 0x2000000
    pub const SPARKS_ON_COUNTER_1: KindFlag; // 0x1000000
    pub const BURNS: KindFlag;               // 0x80020000
    pub const FREEZES: KindFlag;             // 0x200
    pub const REFILLS_EVERY_HIT: KindFlag;   // 0x10000: a counter above 0 also moves on
    pub const DROPS_AT_PROP: KindFlag;       // 0x81000000
    pub const ALWAYS_DROPS: KindFlag;        // 0x8000 (C4)
}
```

L1 names: `Actor::health: [u8; 3]` (+0x5C, 4a g2's field; this unit
reads and writes it); the lifecycle view `heavy_knock_back()` (+0x64
bit 25, P, Q-4dL9-7); `Marker::points` (+0x04) is 4a g1's. Catalogue
entries (`mapping/types.toml`): `Combat` (S-L9-1), `HitTable` (origin
`D_8012C030`, aliases `func_800D8F40`), `HitRow` (`D_80800530`'s row),
`HitCell` (the bitfield views of entries 5 to 10), `RuleTest`
(`D_80802DD4`), `HitMatch` (the result of entry 4).

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `func_80108ED0` + `D_801245D0` | `damageable_handlers<W>() -> MarkerHandlers<W>` | ported (the value the getter hands out) | C1 | fixed |
| F2 | `func_80108EDC` + `D_801245E4` | `damageable_handlers_asking<W>()` | ported | C1 | fixed |
| F3 | `func_80108EE8` + `D_801245F8` | `contact_only_handlers<W>()` | ported | C1 | fixed |
| F4 | `func_80108EF4` | `is_drop_point<W: GridWorld>(world, prop: NodePropRef, _argument: i32) -> bool` (a `PropFilter<W>`) | ported | C2 | fixed |
| F5 | `func_80108F08` | `apply_hit<W: CombatEnv>(world, victim: MarkerId, attacker: Option<MarkerId>, hit: HitMatch)` (a `HitHook<W>`); `CombatWorld::apply_hit` calls it | ported, split (§6) | C3 | fixed |
| F6 | `func_8010A430` | `drops_reward<W: CombatEnv>(world, actor: ActorIndex) -> bool` | ported [D] | C4 | fixed |
| F7 | `_glhittableDll_entrypoint_0` | `HitTable::build_row_index(&mut self)` | ported | C5 | fixed |
| F8 | `_glhittableDll_entrypoint_4` | `match_hit<W: CombatEnv>(world, attacker: MarkerId, target: MarkerId) -> HitMatch` | ported [D] | C6 | fixed |
| F9 | `_glhittableDll_entrypoint_1`, `_3` | `resolve_hit<W>(world, attacker, target) -> bool`; `resolve_matched_hit<W>(world, attacker, target, hit: HitMatch) -> bool` | ported (two items; 1 is "match, then 3") | C7 | fixed |
| F10 | `_glhittableDll_entrypoint_2` | `HitMatch::is_cell` | ported (interface) | C8 | fixed |
| F11 | `_5`, `_6`, `_7`, `_8`, `_9`, `_10` | `HitTable::player_response`, `health_counter`, `knock_back`, `player_damage`, `damage`, `reward` (`&self, hit: HitMatch) -> i32` | ported | C9 | fixed |
| F12 | `func_80800444`, `func_808004D8` | `attacker_kind<W>(world, attacker: Option<MarkerId>, target: MarkerId) -> i32`, `attack_kind<W>(…) -> i32` | ported [D] | C10 | fixed |
| F13 | `func_800D8F40` | `HitTable::row_of_kind` (the field) | moved, dropped as a function (it returns the address of T1) | C11 | fixed |
| F14 | – | `HitTable::cell(&self, hit: HitMatch) -> HitCell` | helper: the cell OR the default; panics for a sentinel (G2) | C9 | preferred |
| F15 | – | `test_rule<W>(world, column, attacker, target) -> bool` | helper of F8 (the column's test against its value) | C6 | preferred |

Counts: 19 originals; 19 planned (F9 two items for two originals, F11
six methods for six), merged 0, split 1 (F5, into helpers), deferred 0,
dropped 0; one moved in (F13).

```rust
/// What the unit needs (stand-ins in the scratch crate).
pub trait CombatEnv: ActorWorld + CombatState + CombatWorld + PhysicsWorld + EffectsWorld
    + PlayerWorld + GridWorld + DeferredWorld + ManagerState + EngineWorld + SoundWorld + JoyWorld {}

#[doc(alias = "func_80108ED0")] #[doc(alias = "D_801245D0")]
/// F1. Touch, strike and shot report to the kind; a hit goes to `apply_hit`.
pub fn damageable_handlers<W: CombatEnv>() -> MarkerHandlers<W>;
/// F2. As F1, and a hit is first offered to the kind (`ask_accepts_hit`).
pub fn damageable_handlers_asking<W: CombatEnv>() -> MarkerHandlers<W>;
/// F3. The three contact reports only; no hit hook.
pub fn contact_only_handlers<W: CombatEnv>() -> MarkerHandlers<W>;
/// F4. Whether the node prop is a drop point (id 0x23A, a literal of the code).
pub fn is_drop_point<W: GridWorld>(world: &mut W, prop: NodePropRef, argument: i32) -> bool;
/// F5. Applies a matched hit; panics without an attacker (Q-5b1-14).
pub fn apply_hit<W: CombatEnv>(world: &mut W, victim: MarkerId, attacker: Option<MarkerId>, hit: HitMatch);
/// F6. Whether a beaten actor drops its reward: always for kinds with
/// `ALWAYS_DROPS`, else a chance by the level (one draw), else `true`.
pub fn drops_reward<W: CombatEnv>(world: &mut W, actor: ActorIndex) -> bool;
impl HitTable {
    /// F7. Each marker kind's first row, or none.
    pub fn build_row_index(&mut self);
    /// F11. The field of the hit's cell OR its row's default; panics for a sentinel.
    pub fn player_response(&self, hit: HitMatch) -> i32; // and the five others
}
/// F8. `NO_ROW` when the target's kind has no row; the first column whose
/// cell is not empty and whose test holds; else `NO_RULE`.
pub fn match_hit<W: CombatEnv>(world: &mut W, attacker: MarkerId, target: MarkerId) -> HitMatch;
/// F9. `false` for `NO_ROW`; `true` for `NO_RULE`; else the hit to the
/// target, then to the attacker, `true`.
pub fn resolve_matched_hit<W: CombatEnv>(world: &mut W, attacker: MarkerId, target: MarkerId, hit: HitMatch) -> bool;
pub fn resolve_hit<W: CombatEnv>(world: &mut W, attacker: MarkerId, target: MarkerId) -> bool;
/// F12. The rules' two tests.
pub fn attacker_kind<W: CombatEnv>(world: &mut W, attacker: Option<MarkerId>, target: MarkerId) -> i32;
pub fn attack_kind<W: CombatEnv>(world: &mut W, attacker: Option<MarkerId>, target: MarkerId) -> i32;
```

**`CombatWorld`** (4a's trait; the interface's F17 with the changes of
Q-4dL9-3): `apply_hit(victim, attacker: MarkerId, hit)`,
`init_hit_table`, `match_hit`, `resolve_hit`, `resolve_matched_hit`,
`hit_player_response` (was `hit_field_5`), `hit_health_counter`,
`hit_knock_back` (5b-1), `hit_player_damage` (was `hit_needs_player`),
`hit_damage`, `hit_reward` (5b-1), `drops_reward` (5b-1) and the methods
of U2, U3 listed there. The World implements each by the free function
or the `HitTable` method.

## 6. The cut

- **Files:** `subsystems/combat.rs` (S-L9-1, F1 to F6, `CombatWorld`'s
  re-export, the apply helpers below); `subsystems/combat/hit_table.rs`
  (T5 to T9, F7 to F15). The two belong together because the table's
  fields are what `apply_hit` spends; they are separate files because the
  table is data with its own loader.
- **`apply_hit` (about 120 lines), in this order** [preferred cut, fixed
  order]:
  1. `hit_is_ignored(world, attacker, hit) -> bool` (private): for a
     player attacker (marker kind 0), `can_attack(slot)` and, only if it
     holds, `attack_counts(slot)`; if either fails and the cell's
     `player_damage` is set, the hit is ignored.
  2. the counter-0 rule (inline: two tests).
  3. `lose_health(world, actor, counter, damage, plain: bool) -> u8`
     (private): the loss (the damage, or 100 over it), stored at once.
  4. `knock_back_from(world, actor, attacker, strength)` (private): the
     attacker's position, the yaw, `set_bounce_yaw`, `set_bounce_angle`,
     `start_bounce(strength + 10 or + 5)`.
  5. `show_hit(world, actor, attacker, counter, info)` (private): sparks
     by counter, fire, freeze, in this order.
  6. `settle_counter(world, actor, counter, info) -> Option<i32>`
     (private): `None` when no counter ran out (and no refill); else the
     refill (99 unless counter 2) and the counter that reacts.
  7. `drop_reward(world, victim, actor, info, reward)` (private): yaw to
     the player plus 180, the position in whole units, the bone point,
     the filter, one of three positions, the deferred `spawn_bouncing`,
     the filter cleared.
  8. `dispatch_contact(victim, attacker, counter)` (4a), then
     `play_hit_sound(world, actor, info)` (private) when a counter above 0
     and a knock back.
- **The handler tables:** three functions returning a struct literal of
  4a's senders and F5; registered by 4a-3's registry under T10.
- **Rules:** `RuleTest::of_column` is a `match` over the 32 columns
  written from the C that defines `D_80802DD4` (two arms, the column
  sets as written there); `test_rule` matches on the test and compares
  with `rule_values[column]`.

## 7. Idioms

- F8's loop is "the first column, in ascending order, whose cell is not
  empty and whose test holds": an iterator with `position`, not a
  counter with a `do`-`while`. The test runs only for a non-empty cell
  (the oracle sees the test's calls).
- F7: per kind, `rows.iter().position(|row| row.marker_kind == kind)`;
  the first row wins, as the original's `found` flag.
- `!can_attack || !attack_counts`: the second is asked only when the
  first holds; write it as `!(a && b)` with that order.
- The drop's floats travel to the deferred call as their bit patterns
  (`f32::to_bits`), as 5b-1's `drop_reward`; the call's hook is 4a's
  `spawn_bouncing`'s deferred hook.
- `health_counter` is decremented after a refill test; name the two
  uses: `counter` (the hit's) and `reacting` (the one `dispatch_contact`
  gets).

## 8. Names (ids N)

| Id | Original | Name |
|---|---|---|
| N1 | `D_801245D0`, `func_80108ED0` | `damageable_handlers`, `HandlersRef::DAMAGEABLE` |
| N2 | `D_801245E4`, `func_80108EDC` | `damageable_handlers_asking`, `DAMAGEABLE_ASKING` |
| N3 | `D_801245F8`, `func_80108EE8` | `contact_only_handlers`, `CONTACT_ONLY` |
| N4 | `func_80108EF4`; node prop id 0x23A | `is_drop_point`; `DROP_POINT_ID` (P) |
| N5 | `func_80108F08` | `apply_hit` |
| N6 | `func_8010A430` | `drops_reward` (5b-1's) |
| N7 | `D_8012C030` | `row_of_kind` |
| N8 | entry points 5 to 10 | `player_response` (P), `health_counter`, `knock_back`, `player_damage` (P), `damage`, `reward` |
| N9 | `func_80800444`, `func_808004D8` | `attacker_kind`, `attack_kind` |
| N10 | actor +0x5C; +0x64 bit 25 | `health` (4a); `heavy_knock_back()` (P) |

Vocabulary: **hit** (a matched cell, `HitMatch`), **cell**, **row**,
**rule** (a column's test and value), **health counter** (one of three
bytes), **damage** (what a hit takes), **reward** (what a beaten actor
drops), **knock back**.

## 9. For the specification and the adapter

- **State words:** `D_8012C030` (920 × s16, −1 ↔ `None`), `D_8012762C`
  (the level, C4), the actor array (health, flags), markers (kind, slot,
  points), `D_80800530` and `D_80802DD4`'s values as `[[rom]]` of the
  overlay `glhittableDll`.
- **Raw values:** `health` any byte; the counter 0, 1, 2 (3 only as the
  G3 case, a panic); damage 0 to 7; knock back 0 to 7; the level 0x0E
  to 0x1B and others.
- **Thresholds and specials:** C3's `damage >= 2` (1, 2); the health
  reaching exactly 0 (health equal to the loss, one above); 100 over the
  damage for damage 1 to 7 (`PLAIN_LOSS` on and off); the bone point
  exactly zero and one component non-zero; C4 at each level: the level
  word as a state scalar with every value 0x0E to 0x1B as `special`, and
  `Rng::chance` (`func_800DC298`) as a stub with `args = ["f32"]`
  (the level's literal is logged and compared) and `value =
  "random_bool"` (both outcomes); `drops_reward` with and without
  `ALWAYS_DROPS` (the `kind_has` stub).
- **O9 inputs:** C3 with counter 2 running out, a reward, `drops_reward`
  true, and a victim position of 3.0e9 (stops at the conversion after the
  stores); and a marker radius of 6.0e8 on the prop path.
- **Objects and layouts:** the victim and the attacker as `Actor*` and
  `Marker*` layouts (health at +0x5C, the flag words, position,
  rotation), the attacker's marker as a `ptr` input that is NULL in
  some cases (the panic of Q-5b1-14 is compared as how the call ended);
  the kind's flags through `kind_has` (`func_80102F74`) as a stub
  (`args` the actor and the flag, `value = "random_bool"`), so each
  flag test of C3 and C4 is logged and both answers occur.
- **Stubs and order (C3):** `actor_of_marker` runs for real; the hit
  table's entries run for real (`allow`) with the ROM rows; stubs in the
  order of §6, each with its arguments in `args`; `drops_reward` as
  `random_bool`; `nearest_prop` with two `{ out = ... }` arguments (the
  prop pointer as `{ out = "ptr", object = ..., nullable }`, the
  position as `"i16[3]"`); `DeferredCalls::push` logs its words (the
  floats as their bit patterns, which is what the original passes).
- **The prop filter (C2):** in C3 it is an argument of the grid
  search's stub, logged as a pointer: the adapter passes the original's
  address of `func_80108EF4` (`call.address_of`). C2 itself is a
  function of the spec with a `NodeProp*` input (the id at +0x08) and an
  `i32`.
- **The getters (C1):** each returns the address of a table in the
  build's data; the adapter answers `call.address_of` of the table's
  symbol for the `HandlersRef`. The tables' words are not compared (ROM
  content naming functions, R-hook); a unit test checks that each
  handler of `MarkerHandlers<W>` is the port of the function the table
  names (the porter reads the names from the C, not the ROM).
- **C10 through C6:** the rule table's two functions run for real
  (`allow`), with `attack_on` and `has_transformation_in` as stubs
  (`random`, the target's register as the second argument).
- **Adapter derives:** the address of `D_8012C030` (C11); `HitMatch` as
  the word.
- **Unit tests:** `RuleTest::of_column` against the 32 columns (from the
  C, by the porter); `HitCell`'s six views on a cell with every bit set
  and on single bits.

## 10. Considered and rejected

- **A new `GridWorld::nearest_prop(origin, kind, radius) ->
  Option<(NodePropRef, ShortVec3)>` on L7 for the drop's search** (the
  planner's Q-4dL9-5): rejected by P2-141: 4b's settled
  `SpatialWorld::nearest_prop` is the function's one name.

- **`Option<HitMatch>` with an enum for the two sentinels** (the
  mapping's rust_note): the interface fixes `HitMatch(i32)` with two
  constants [O4: the callers treat −1 and −2 differently and pass the
  word on].
- **A decoded `HitCell` struct of six fields:** the entry points OR the
  default's field with the cell's field, which is the OR of the words
  read through one view [O3]; a decoded struct would duplicate the
  halfword.
- **The rule table as `[fn(...); 32]` read from the ROM:** function
  pointers are code (R-hook); the values beside them are data.
- **Stubbing the hit table's fields in `apply_hit`'s test:** the fields
  are this module's state; running them keeps the test on the real rows.
- **`apply_hit` taking `MarkerId` for the attacker:** it is a `HitHook`
  stored in handler tables; the hook type has `Option` (4a T10's form).
- **One function per `apply_hit` step with the whole state as
  arguments:** the helpers take the world and the ids; no context struct
  is needed (at most six parameters).

## 11. Open questions (group-wide; ids Q-4dL9-n)

- **Q-4dL9-1 (against 4a's interface T10 and 4d's T24). One hit, two
  types.** 4a's `HitKind(i32)` (the hook's third parameter, `dispatch_hit`)
  and 4d's `HitMatch(i32)` are the same word: entry 4's result, which the
  dispatch carries to the hook and the hook hands to entries 5 to 10.
  Options: (a) `HitHook<W>` and `dispatch_hit` take `HitMatch`; `HitKind`
  goes (4c g4 and 4a g3 rename one type); (b) both stay with `From` both
  ways. Blocks F5, F9. Recommended (a) (5b-1 already plans with
  `HitMatch`, 4d §5.2.3 row 4).
  **Answered (2026-11-18, P1-14):** (a): `HitHook<W>` and `dispatch_hit` take `HitMatch`, and `HitKind` goes (4a g3 and 4c g4 rename).
- **Q-4dL9-2 (demand on 4a-3). The state of `subsystems::combat`.** No
  root plan declares it. Proposed: `Combat { hit_table: HitTable }` with
  `CombatState` (S-L9-1), a field of the concrete `World`. Blocks T1 to
  T3.
  **Answered (2026-11-18, P4-01):** demand accepted; 4a adds `Combat { hit_table: HitTable }` as the state of `subsystems::combat`.
- **Q-4dL9-3 (against 4d's F17 names). The owner's names of the hit's
  fields.** `hit_field_5` is the player's response (4c g4 reads 1 to 5
  and 7 to 11 as two responses) and `hit_needs_player` is the damage a
  hit does to a player (4c g4: 3 is all of it; `apply_hit` ignores a
  hit with player damage from a player who cannot attack). Proposed:
  `hit_player_response`, `hit_player_damage`; and 5b-1's
  `hit_knock_back`, `hit_reward`, `drops_reward` added to `CombatWorld`.
  4c g4 and 5b-1 rename at their plan checks.
  **Answered (2026-11-18, P2-116):** the owner's names (`hit_player_response`, `hit_player_damage`), with 5b-1's additions on `CombatWorld`.
- **Q-4dL9-4 (against 4a's interface row of `chbounce_entrypoint_2`).
  `set_bounce_speed` is the spawn angle.** Entry 2 writes the bounce's
  running angle (`D_80127188`'s first word; the C reaches it as
  `D_8012716C[7]`); `apply_hit` and 5b-1's walker pass a yaw, and
  `spawn_bouncing`'s "speed" is the yaw plus 180 that `apply_hit` queues.
  Proposed: `set_bounce_angle(angle: f32)`; 4a g2's `spawn_bouncing`
  parameter `angle`. With it (U5, `bounce.md`): entry 3 is 5b-1's
  `set_bounce_yaw` (the yaw of a thrown bounce), entry 5 5b-1's
  `start_bounce(row, actor)`, and entry 10, the interface's
  `bounce_is_settled`, answers the opposite: `true` while the bounce is
  fresh (flying and younger than 1.2 s), so `bounce_is_fresh` (U5).
  **Answered (2026-11-18, P2-09):** `set_bounce_angle` (4a's `set_bounce_speed` renamed) and `bounce_is_fresh` added.
- **Q-4dL9-5 (demand on L7). The drop's prop search.**
  `_gccubesearch_entrypoint_16` is not in the interface's `GridWorld`.
  Proposed (after Q-g3-10): `GridWorld::nearest_prop(origin: &IntVec3,
  kind: i32, radius: i32) -> Option<(NodePropRef, ShortVec3)>` (the
  original returns the prop and its position through two out-words).
  **Answered (2026-11-18, P2-141):** against the planner: C3 uses 4b's settled `SpatialWorld::nearest_prop(position, kind, radius)` (4a §15, Q-g3-10), as L8 did; the proposal moved to §10.
- **Q-4dL9-6 (O5). Narrowed domains in this unit.** `match_hit` and the
  two resolves take the attacker as `MarkerId` (the interface's form):
  every caller read passes a marker (the player's marker, the ice
  marker, eggs, `ch/laundry`; the collision's area hits pass `None` only
  from `func_80109C20`, which has no caller; not data-driven, no
  pointer). The rule tests keep `Option` (their entry points test NULL).
  Recommended: accept.
  **Answered (2026-11-18, P2-142):** accepted: the attacker as `MarkerId`; the null-marker path is the one §E2 (Q-5b1-14) found unreachable.
- **Q-4dL9-7 (names, Q-4d-10's way). Provisional names:** the kind flags
  of T11, `heavy_knock_back` (+0x64 bit 25), `DROP_POINT_ID` (0x23A),
  `player_response`, `player_damage`. For the author or the owners of
  the words (4a for the kind flags).
  **Answered (2026-11-18, P2-143):** accepted as (P), read from the uses.
- **Q-4dL9-8 (G1 reachability).** Whether any marker kind of 920 or more
  is created in the game (the kinds come from the descriptors, ROM
  content of wave 5). Recommended: the panic as planned; a grep of the
  descriptors at wave 5.
  **Answered (2026-11-18, P1-22):** panic with a unique message and a DEVIATIONS row marked as a glitch candidate; the case checks found no marker kind of 920 or more in the descriptors (G1).
- **Q-4dL9-9 (against 4b-1's `PropFilter` argument).** `apply_hit` passes
  the victim actor as the filter's word; the filter ignores it. Proposed:
  the port passes the actor's index as the word and the adapter maps it
  to the actor's address.
  **Answered (2026-11-18, P2-35):** pass the actor's index; the adapter maps it to the address.
- **Q-4dL9-12 (against 5-0 §3.3, §3.6 and §3.8; with 4c g6's G2). The
  core's kinds and 5-0's kind items.** The two ice kinds (U3, U4) are
  core kinds in stage F's form, registered "from a list the core
  exposes" (5-0 §3.8). Their descriptor functions return `KindEntry<W>`
  and their hooks reach their blocks with `local_mut`, `block_mut`,
  which 5-0 declares in `bt_game_content::kind`; the core cannot use
  that crate. Options: (a) `KindEntry`, `KindDataRef` and the six
  accessors live in `bt_game_core::actors::framework::local` beside
  `KindBlock`, and `bt_game_content::kind` re-exports them; (b) the ice
  kinds move to `bt_game_content` (against the mapping, and the hit
  reaction of the core calls them). Recommended (a). The list:
  `freeze::freeze_kinds<W>() -> Vec<(ActorId, KindEntry<W>)>`. Also:
  `impl KindState for TrackedActor` (4a g3's record in data block 1,
  U3's `IceLink`).
  **Answered (2026-11-18, P1-17):** (a): `KindEntry`, `KindDataRef` and the block accessors move to `bt_game_core::actors::framework` (beside `KindBlock`), `bt_game_content::kind` re-exports them, and the core exposes its kind lists (`freeze_kinds<W>()`).
- **Q-4dL9-13 (against 4a's actor table §4.1 and §4.2, R-field and
  R-bit; joins Q-5c6-7).** The ice kinds keep values in fields the
  table gives other meanings or none: ids bits 8..0 (the block's
  sparkle countdown, the chunk ice's piece count); behaviour bits 15..7
  (4a g3's `instance_number`: the chunk ice's reach in whole units,
  which it writes); lifecycle bit 20 (the chunk ice's `shattered`);
  presentation bits 23..20 (both kinds' saved target classes). And L9
  decides on two bits stage F knows only as "cleared on deletion" and
  names them by R-bit: presentation bit 2 `frozen` (`frozen()`,
  `set_frozen`) and behaviour bit 24 `resists_freeze` (P: what sets it
  is not found). Options: (a) as Q-5c6-7 (a): one accessor per field in
  the framework (`ActorIds::spare`, `BehaviourFlags::instance_number`,
  `LifecycleFlags::bit_20`, `PresentationFlags::nibble_20`, names for the
  owner), each kind wraps it in a view named by meaning; the two named
  bits as proposed; (b) each first toucher names the field. Recommended
  (a). The views of U3 and U4 over the framework's accessors.
  **Settled (2026-11-18, P3-19):** §E, Q-5c6-7 (a): 4a's neutral accessor per storage field (lifecycle bit 20 is `kind_latch`; the ids word's low nine bits and presentation bits 23..20 are neutral fields), each kind wrapping it in private views; the two bits L9 names as proposed.
- **Q-4dL9-14 (answers 5b-1's Q-5b1-8; against stage F's `ReplyRef`).**
  `ICE_CHUNKS` answers with a list of the replier's ROM rows and the
  count. L9 declares the row (`IceChunkRow`, 12 bytes: bone, scale,
  model, parent), the list (`IceChunks { rows }`) and the reference
  (`IceChunksRef { list, count }`) in `combat::freeze`; stage F's
  `ReplyRef` gets the variant `IceChunks(IceChunksRef)`; the lists stay
  in the content's data (5b-1's `WalkerData::ice_chunks`, the flyer's,
  the dinosaur's), numbered by `bt_game`'s loader, and the core reads
  one through `IceChunksWorld::ice_chunks(list)`, which `bt_game`
  implements. Options: (a) so; (b) the lists copied into
  `Combat::freeze` at load. Recommended (a).
  **Settled (2026-11-18, P3-20):** §E's typed `ReplyRef` variants: stage F adds `IceChunks(IceChunksRef)`, owned by L9, as (a).
- **Q-4dL9-15 (against 4a g1's `play_one_shot`, F32).** U3's freeze and
  shatter sounds pass no position (the sound script runs without one);
  4a's signature takes `&Vec3`. Proposed: `position: Option<&Vec3>`.
  **Answered (2026-11-18, P2-10):** `position: Option<&Vec3>` on 4a g1's `play_one_shot`.
- **Q-4dL9-10, Q-4dL9-11** are U2's (`homing.md` §11): the homing
  record's size and the velocity as a parameter (against the
  interface's T22 and F17); `set_searcher` takes `PlayerSlot` (O5).
- **Q-4dL9-16 (demand on 4b-2: `Physics::bounce`).** U5's leaf state
  `BounceSpawner` as a field of `Physics`, reached through
  `PhysicsState`.
  **Answered (2026-11-18, P4-05):** demand accepted; 4b-2 adds `Physics::bounce: BounceSpawner`.
- **Q-4dL9-17 (against L8's name of the follower's +0x1C).** The bounce
  keeps its start height in the follower's float that L8 names
  `animation_duration`. Recommended: use L8's name and say so (5-0
  §4.1's rule).
  **Answered (2026-11-18, P2-144):** L9 uses L8's name `animation_duration` and says so.
- **Q-4dL9-18 (demand on stage F / 4a g1).** A setter
  `PresentationFlags::set_bounces(bool)` beside stage F's view.
  **Answered (2026-11-18, P4-02):** demand accepted; stage F's tail adds `PresentationFlags::set_bounces(bool)`.
- **Q-4dL9-19 (demand on 4b-2: `Physics::deflect`).** U6's leaf state
  `KeepOut` as a field of `Physics`.
  **Answered (2026-11-18, P4-05):** demand accepted; 4b-2 adds `Physics::deflect: KeepOut`.
- **Q-4dL9-20 (against 4b-3's F30 and 4c g1's F4).** The camera's two
  deflections take the volume (centre, offsets, radius), not three
  `i32` and a float; 4c's `push_out_of_box_from` takes four references
  and is renamed `push_out_of_turned_box`. The forms of `deflect.md`.
  **Answered (2026-11-18, P2-47):** accepted: the forms of `deflect.md`; 4c's `push_out_of_box_from` becomes `push_out_of_turned_box`.
- **Q-4dL9-21 (against 4b's collision triangle and 4c's names).** 4c's
  `water_triangle_of(slot) -> CollisionTriangle` (4c-1's `water_height`
  renamed) and a view `CollisionTriangle::current_id()` (flags bits
  30..27).
  **Answered (2026-11-18, P2-81):** 4c's `water_triangle_of(slot) -> CollisionTriangle` (4c-1's `water_height` renamed) and the view `CollisionTriangle::current_id()` in 4b-1.
- **Q-4dL9-22 (core kinds).** The two water-current kinds join
  Q-4dL9-12's list (`current_kinds<W>()`).
  **Answered (2026-11-18, P1-17):** core kinds; they join the core's kind lists (`current_kinds<W>()`).
- **Q-4dL9-23 (the root `actors::hazards`).** No owner in the 4a or
  wave-5 plans; the committed placeholder is
  `bt_game_content::actors::hazards`. Recommended: L9 creates
  `bt_game_core::actors::hazards` for the fog (a core kind, the 4d
  interface's cut); the content placeholder stays for wave 5.
  **Answered (2026-11-18, P1-19):** (a): L9 creates `bt_game_core::actors::hazards` with `pub mod gas_fog;`; the fog is a core kind.
- **Q-4dL9-24 (against stage F's `MessageReplies`; with L5).** The fog
  lends the frame's display list to a companion through the pointer
  register with message 0xAB (L5's `DRAW_NOW`, whose exploder reads it).
  Recommended: `MessageReplies::lend_display_list` /
  `take_display_list` (the list moved in and back).
  **Settled (2026-11-18, P3-20):** §E's typed `ReplyRef` variants: stage F adds a display-list variant for the fog's lend (with L5's `DRAW_NOW`).
- **Q-4dL9-25 (names).** Message 0x4F `DISMISS` (P).
  **Answered (2026-11-18, P2-18):** (a): `DISMISS` goes into stage F's `Message` as (P); the wave-5 receivers use it.
- **Q-4dL9-26 (joins Q-4dL9-13 and Q-4dL9-12).** The fog's lifecycle
  bit 19 (`fading_armed`, P; L8's talk request), the top six bits of
  `instance_number` (its state), behaviour bit 17 and presentation bit
  5; the fog joins the core's kind list (`hazard_kinds<W>()`).
  **Answered (2026-11-18, P1-17):** the fog is a core kind in the core's lists (`hazard_kinds<W>()`); its fields use 4a's neutral accessors with private views (P3-19).

**The mapping's entries of U1 (read in full 2026-11-17), answered:**

- `core2/1EE27C0.c`, open question 1 (the three 0x14-byte blocks with no
  caller): they are marker handler tables, handed out by the getters
  that about 180 descriptors store (C1); `MarkerHandlers<W>` values
  (Q-4d-8 (a), T10).
- Open question 2 (the three health slots): the counter is the cell's
  `health_counter` (0 to 2); a counter that runs out is refilled to 99
  unless it is counter 2, and the drop follows as §6 steps 6 and 7 say
  (C3). The names stay the cell's; no slot name is added.
- Open question 3 (`func_8010A01C`): not L9's (the collision queries).
- The rust note's `flag ? n : 100/n`: C3's loss (§6 step 3, the
  `PLAIN_LOSS` flag). The floats passed as bit patterns: the deferred
  push takes words, so the port converts with `to_bits` at the call
  (§7); typed parameters are the deferred hook's owner's (4a g2).
- `gl/hittableDll.c`, the open question on the names of the 20 attack
  kinds and 12 hit ids: the values are ROM content (`rule_values`); the
  attack kinds are 4c's (`attack_on`), the hit ids are marker kinds; L9
  adds no names. Attack kind 6 and the player flags: C10 calls 4c's
  `attack_on` and `has_transformation_in(slot, mask)`; their meaning is
  4c's.
- The asm review (32 columns = 20 attack-kind rules and 12 marker-kind
  rules; `func_800F52B8` returns a value although the C says `void`):
  `RuleTest` (T9) and C10's [D] form. The rust note's
  `Option<HitMatch>` and decoded `HitCell`: rejected in §10.

## 12. Checks

- [x] The C of all 19 functions read in full; each appears once in §5
      (F13 additionally, moved in).
- [x] Contract complete; stop points (C3's two conversions) and wraps
      (none) named for every row.
- [x] Thresholds with specials (§9); the level chances by a fixed seed.
- [x] Pointers into tables: rows by `HitMatch` (O14), the handler tables
      by `HandlersRef`.
- [x] Closed sets: `RuleTest` (enum, code); the counter, fields as raw
      `i32` (they come from data and callers compare them).
- [x] No `&mut` output.
- [x] No duplicate type: grep of `types.toml`, the crates and the scratch
      crates for `HitMatch`, `HitKind`, `health`, `HandlersRef`.
- [x] One representation: Q-4dL9-1.
- [x] `apply_hit` cut into seven helpers; no signature over six
      parameters.
- [x] No repeated block (the three drop paths share the push: one call
      site with the chosen position).
- [x] No placeholder name; provisional ones listed (Q-4dL9-7).
- [x] ROM content named (T2, T3), no values.
- [x] No body, formula or quoted C.
- [x] Ids, fixed/preferred, rejected forms.
- [x] Questions with options and recommendations.
- [x] Declarations compiled: `workers/p4d/l9/src/subsystems/combat/{mod,hit_table}.rs` (`cargo check` clean, no warnings, against stand-ins in `standins.rs`).
- Not checked: the [D] register of `func_800F52B8`'s second argument
  (porter, in the assembly); whether `KindFlags::has` tests any or all
  bits of a two-bit flag (4a's semantics, used as given).
