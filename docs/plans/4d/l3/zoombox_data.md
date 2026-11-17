# Plan: bt_game_core::subsystems::dialog::zoombox_data (from overlays/gc/zoomboxdata.c, decomp dd255b2)

Progress note of the group: in `zoombox.md`. Group questions Q-4dL3-n:
`zoombox.md` §11.

## 1. Summary

The portrait table: for every portrait the sprite asset, its offset in the
box and its voice points (a sound or a jingle, with volume and pitch
ranges). Seven functions read it; one plays a portrait's voice. 697 lines
of C, of which 690 are the table: the port's code is short, the table is
ROM content (§8).

## 2. Contract (ids C)

| Id | Original(s) (callers) | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | ep1, 2, 3, 4 (zoombox) | r the row | – | none | ep2 the two signed bytes; ep3 the count byte | none | portrait: data-driven (U3's codes + 12, menus' literals, the caller's portrait) | ep2, ep4 out-pointers returned (O6) | – |
| C2 | ep0 (root C0130 through the root's call, zoombox's blip) | r row, points | music track queries and start, RNG (secondary stream), sound source calls in order | none | volume and pitch converted as the original (int range, float range) | none | as C1 | – | – |
| C3 | ep5, ep6 (zoombox, L4, the menus' kinds) | r row | `func_800D58FC` | none | – | none | as C1; `Portrait::NONE` tested first | – | – |

Bounds: a portrait beside the 210 rows panics ("portrait beside the
table", DEVIATIONS: the original reads beside the table, no caller passes
one in the shipped data as far as grepped). ep4 reads through the row's
pointer without a test: a row without points panics ("voice point of a
portrait without voices", glitch candidate: the zoombox reaches it only
with a voice mode other than silent for such a portrait). ep0's loop
draws again while the drawn point's volume is 0; walked for every row
(`notes/scan_portraits.py`, counts only): no row with points has all
volumes 0, so the loop ends on the shipped table; the port keeps the loop
as it is (no bound added).

Exceptions: O6: none left (ep2, ep4 return). O7: ep0 keeps the order of
its draws (point, volume, pitch) and of its source calls.

## 3. State (ids T)

| Original | Class | Becomes |
|---|---|---|
| `D_80800AA8` (210 rows) and the point arrays `D_808000xx` it points to | initialised data | `PortraitTable` (T4, ROM, read by `bt_game`'s loader; R-1.10) |

No bss; no state between calls.

## 4. Types (ids T)

As compiled in `workers/p4d/l3/src/zoombox_data.rs`:

- **T1 `Portrait(pub i16)`** [fixed, O2 newtype; Q-4dL3-1]: ids are
  data-driven; `NONE` names the one literal the code tests.
- **T2 `VoicePoint`** [fixed, O14]: sound, volume, pitch; the jingle view
  (`is_jingle`, O3: the pitch's sentinel).
- **T3 `PortraitEntry`** [fixed]: `voices: Option<Vec<VoicePoint>>` (O4:
  the NULL pointer; the count byte is the vector's length; padding is no
  field, O10).
- **T4 `PortraitTable`** [fixed, R-4.8: one loader].
- Constants `BLANK_PORTRAIT_ASSET`, `NON_PICTURE_ASSET_TYPE`: literals of
  the code (not table data).
- Catalogue: `Portrait`, `VoicePoint` (alias `ZoomPt`), `PortraitEntry`
  (alias `ZoomEntry`), `PortraitTable`.

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Contract | |
|---|---|---|---|---|---|
| F1 | ep1 | `PortraitTable::asset` | ported | C1 | fixed |
| F2 | ep2 | `PortraitTable::offset` | ported (O6 returned) | C1 | fixed |
| F3 | ep3 | `PortraitTable::voice_count` | ported | C1 | fixed |
| F4 | ep4 | `PortraitTable::voice_point` | ported (O6 returned) | C1 | fixed |
| F5 | ep0 | `play_portrait_voice` | ported | C2 | fixed (4d F5) |
| F6 | ep5 | `portrait_asset` | ported | C3 | fixed (4d F5) |
| F7 | ep6 | `has_portrait` | ported | C3 | fixed (4d F5) |
| – | (helper) | `PortraitTable::row` | new (one bounds check) | C1 | preferred |

7 functions: 7 ported, none merged, split, deferred or dropped. All have a
caller in the game.

World: `ZoomboxDataWorld` (supertrait of `ZoomboxWorld`): the table, the
asset type, music tracks, the secondary RNG, one call for the voice
source's sequence (`play_voice_sound`, the original's six calls in order
inside the implementation, R-4.7: the sound adapter checks the order).

## 6. The cut

One file `zoombox_data.rs`; the table's Rust type there, its loader in
`bt_game` (R-4.8). F1 to F4 are table methods (they need nothing else).

## 7. Idioms

- ep0: the jingle case tests the first point only; the draw loop is a
  `loop` with the volume test at its end (as the original).
- RNG: the secondary stream (`next_secondary_*`); the draws' order is
  behaviour.

## 8. Names (ids N)

| Original | Name |
|---|---|
| `ZoomEntry` / `ZoomPt` | `PortraitEntry` / `VoicePoint` |
| ep0, 5, 6 | 4d's fixed names |
| ep1 to 4 | `asset`, `offset`, `voice_count`, `voice_point` |

## 9. For the specification and the adapter

- The table as a `rom` region of the case (no values in the spec; the
  adapter reads it from the pinned ROM).
- Stubs: RNG (or `allow` it with a seed state), music, sound sources,
  `func_800D58FC`.
- Specials: the first and last row; `NONE`; a row without points (ep3,
  ep0); a jingle row with the track playing and not; ep4 on the last
  point. ep4 on a row without points: unit test only (panic).

## 10. Considered and rejected

- **The count as a field beside the vector:** duplicates the length; the
  adapter derives it.
- **A bounded draw loop in ep0:** the shipped table ends it; a bound would
  change behaviour for modded data only and is not the original's.
- **Hard-coding the table in Rust:** §8, ROM content.

## 11. Open questions

None of its own; Q-4dL3-1 (the `Portrait` newtype in 4d's signatures).

## 12. Checks

- [x] All 7 functions read; each once in §5.
- [x] The table typed (O14); no values in the plan.
- [x] Bounds and NULL reads with panics and DEVIATIONS rows.
- [x] Declarations compile.
- [ ] Not checked: whether a dialog asset names a speaker without voice
      points with a voicing box (data walk of all dialog assets; the
      porter's or the glitch list's).
