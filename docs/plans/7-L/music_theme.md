# Plan: bt_audio::music::theme and ::tracks, the per-frame theme update (from core2/1ED68A0.c, core2/1ED4E30.c, decomp dd255b2)

> **Answers applied (2026-12-19):** the author answered Q-7L-1 to Q-7L-8, M1 to M3, E1 to E3 and B1 to B3, all as recommended; each question carries its answer line.

> **Progress note (group 7-L; updated 2026-12-19, final).**
> - **Cut into units:** `music_theme.md` (5 functions, this plan), `effects_mirror.md` (2), `lighting_environment_map.md` (1). Part B in `none_check.md`. No other lower-crate function is plannable (Group report, at the end).
> - **Done:** the true list (`B/workers/p7/g7_L/scripts/true_list.py`, output `true_list.tsv`); the three plans; the declarations in `B/workers/p7/g7_L/src/` (`music_theme.rs`, `effects_mirror.rs`, `lighting_environment_map.rs`), `scripts/check.sh` clean; part B (`none_check.md`); the Group report.
> - **Next:** nothing in scope; the open questions go to the coordinator.
> - **C read in full:** func_800FCFB0, func_800FD2A0, func_800FDBB8, func_800FDC58 (core2/1ED68A0.c, with the file's header of declarations); func_800FB968 (core2/1ED4E30.c); func_800BC8F8, func_800BC948 (core2/1E95F80.c); func_8010F070 (core2/1EE8860.c); the four shadow functions of core2/1E7F6A0.c and their helpers func_800A5EC4, func_800A61D4; every one of the 136 `none::*` functions (part B) and the callers named there; the 17 open lower-crate functions outside `bt_core::memory` and `::collections` (Group report), and `heap_bytes_free`, `heap_largest_free`, `func_8001BDAC`, `func_8001B7B8`.

## 1. Summary

The theme's per-frame update chooses which record of the theme's table of track variations the main track plays with (channel mask and tempo per variant), starts and stops up to three auxiliary tracks, drives the two ambient sources of some variation modes, and refreshes the volume. The track manager's update (`func_800FB968`) calls it once a frame between the slots' update and the mute and fade passes.

Shape: five methods of `Music`, beside the theme's existing setters in `theme.rs` and the track manager in `tracks.rs`. The pointers into the table become `ThemeEntryRef` (O14, Q-1 decided); the table grows from 19 to 72 records (Q-7L-1). The two long functions are cut into helpers (§6). One new environment trait asks for the main player and the map sections.

## 2. Contract

| Id | Original | Reads / writes | Calls (in order) | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_800FCFB0`; 3 callers in the TU (F2, F3, F4), slot 0 or 1 from code, any slot from the phase table | `D_80135A20/3C/30` (aux slots), `D_80135A40`, `D_801359D5` | `func_800FCCD4`, `func_80017764`, `func_800FC688`, `func_800FC97C`, then per variant `func_800FCED0`, `func_800FCDE0` | integer division of the tempo constant by the record's tempo (break 7 at 0): first path before any store; second path after the slot's track, the start and the pair are written | `variant` tested only (`bool`, O1); slot used as an index | `D_80135A40` increment (`wrapping_add`) | slot 0..=2 (code: 0, 1; table: any word, Q-7L-4) | the record's address from `ThemeEntryRef` (O14) | none |
| C2 | `func_800FD2A0`; 1 caller (F4) | `D_801359C0+0x20` (mode), `+0x28`, `+0x11`, `+0x40`, `D_801359D1`, `D_80135A04`, `D_80135A1E`, `D_80135A44`; ROM `D_801241E4..D_80124218` | `func_800CBBE0`, F1, `func_800FEDC4`, `func_800F10B4`, `func_800EEAD4`, `_gcmapsects_entrypoint_7`, `func_800DA298`, `func_800EFFB4`, `func_800D8FF8` | none of its own; inside `func_800FEDC4` (volume conversion, existing) and F1 | mode `s16` switch without default; section byte switch without default | none | mode: any `s16` (the level table's column); others: no reaction (O2) | rectangle, points, phase records as ROM words | none |
| C3 | `func_800FDBB8`; 1 caller (F4) | `D_80124224[D_80135A00]`, `D_80135A04` | F1 | inside F1 | the record's slot word as it is | none | phase 0..=22 (Q-7L-4) | phase records as ROM words | none |
| C4 | `func_800FDC58`; 1 caller (F5), its argument is never read | the theme state `D_801359C0` (+0x00..+0x41), `D_80135A04/08`, aux slots, `D_80135A1E`, `D_80135A44`, ROM table | `func_800D8FF8`, `func_80090200`, `func_8008FF94`, `func_8008FE68`, `func_800CCEF4`, `func_800CBBE0`, `func_800CBC00`, `func_800CBBE0` (again), F1, `func_800DA298`, F2, F3, `func_800FCCD4`, `func_800FCAE0`, `func_800FCA90`, `func_800FE914`, `func_800FC97C`, `func_800FCDE0`, `func_800FCED0`, `func_800FC934` | (a) integer division by the selected record's tempo, after `D_80135A08`, `+0x10`, `+0x0F` and the channel call; (b) float→int of quotient × tempo factor, at the same place; (c) inside callees | `+0x10` stores the variant byte; `+0x0F` counter | `+0x0F` decrement only when not 0 (no wrap); `D_80135A40` decrement (`wrapping_sub`) | zone kind used as a record index unchecked (Q-7L-4) | `D_80135A04/08` addresses from `Option<ThemeEntryRef>` | the 666 of the fade call is a literal converted at compile time: no stop |
| C5 | `func_800FB968`; 3 callers in core2/1E80A70.c (bt_game) | `D_801359B1`, the six track slots `D_801357D0`, `D_801359B0` | `func_800D8FF8`, `func_80090200`, `func_800A5490`, per slot `func_800F13F0`, `func_80017778`, `func_800FB774`, `func_80017534`; `func_800175F0`; F4; per slot `func_80017EC0`, `func_800170D4`, `func_80017070`, `func_800177C4`, `func_80017404`; per fading slot `func_800D8FF8`, `func_80017404`, `func_800FB774` | none of its own (the `s16` volume casts are integer); inside F4 and the slots' update | slot volume `i32` stored to `s16` by the cast | `volume += step` (`wrapping_add`), `(s16) volume` (`as i16`) | any slot state | none new | none |

**Exceptions.**
- **C1-a [O7, O9].** F1's tempo-then-channels block repeats four times; one helper H7 replaces it. Order kept: the division happens where the inline code had it, after the second path's stores. Stopping input: a record whose tempo for the variant is 0, the slot empty, the track not playing.
- **C4-a [O9].** The application (H3) keeps the original's order: the selected record and the variant are stored and the channels are set before the tempo is divided and converted. Stopping inputs: (a) a selected record with tempo 0 and the main track not -1; (b) tempo factor (+0x04) of 1e30 with a tempo above 0.
- **C4-b [O6].** None: the player position is returned (`main_player_position`), the local array of the C is not an output.

## 3. State

| Original | Class | Becomes |
|---|---|---|
| `D_801359C0` +0x00..+0x41 | game state | `ThemeState` fields (existing); +0x3C new: `countdown: f32` (T4) |
| `D_80135A04` | game state | `ThemeState::selected_entry: Option<ThemeEntryRef>` (T4, O4, O14) |
| `D_80135A08` | game state | `ThemeState::applied_entry: Option<ThemeEntryRef>`, replacing `u32` (T4) |
| `D_80135A1E` | game state | `ThemeState::returned_by_section: bool` (T4; writers store 0/1 only, O1) |
| `D_80135A44` | game state | `ThemeState::blend: f32` (T4) |
| `D_80135A20/3C/30`, `D_80135A40` | game state | `ThemeState::aux`, `aux_count` (existing) |
| `D_801357D0`, `D_801359B0/B1` | game state | `Music::tracks`, `fades_pending`, `paused` (existing) |
| `D_80123E84` (72 records) | initialised data | `MusicTables::theme_entries` (existing type; loader reads 72, Q-7L-1) |
| `D_801241E4` (4 floats) | initialised data | `MusicTables::variation_rectangle: [f32; 4]` (T3) |
| `D_801241F4`, `D_80124200`, `D_8012420C` | initialised data | `MusicTables::variation_points: [Vec3; 3]` (T3) |
| `D_80124218` | initialised data | `MusicTables::blend_centre: Vec3` (T3) |
| `D_80124224` (23 records) | initialised data | `MusicTables::phase_tracks: Vec<PhaseTrack>` (T2, T3) |
| `pos`, `retry_count` locals | scratch | locals |

All new fields start at zero / `None`, as the bss.

## 4. Types

Declared in `B/workers/p7/g7_L/src/music_theme.rs` (compiled).

- **T1 `ThemeEntryRef(pub u8)`** [fixed, O14]: an index into `MusicTables::theme_entries`. Associated constants for the 14 named records, each with `#[doc(alias = "D_…")]` (names N2, provisional, Q-7L-3). A `u8` holds the 72 indices; the zone-kind and entry-index paths build it from an `i32`/`i16` with a checked conversion that panics outside 0..72 (the original reads past the table: G latent, Q-7L-4). Catalogue: origin `FDC58Entry *` of core2/1ED68A0.c.
- **T2 `PhaseTrack { slot: i32, track: i32 }`** [fixed]: `E_FDBB8`. `slot` keeps the word (-1 for none, O4: one test `!= -1`).
- **T3 the new `MusicTables` fields** [fixed: R-1.10; names preferred]. Loader: whoever builds `MusicTables` (today the oracle's adapter from `[[rom]]` entries; the game's loader later).
- **T4 the new `ThemeState` fields** [fixed: O1, O4, O14]. `applied_entry` changes type; `init_level_theme` (level_theme.rs) sets it to `None` instead of 0.
- **`UNDER_WATER_MEDIUM: i32 = 2`** [preferred]: the medium value F4 tests; the environment returns the value as it is (O13 does not apply: not 0/1).
- Flag constants in theme.rs [names preferred, Q-7L-3]: `FLAG_LIFE_SAPPED = 0x360` (bt-game-core's `JINGALING_LIFE_SAPPED`; bt_audio cannot use that crate), `FLAG_TOWER_OF_TRAGEDY_DONE = 0x3B`, `FLAG_HAG_ONE_DEFEATED = 0x43`, `FLAG_LAGOON_UFO = 0x9F0` (set by `overlays/ch/lagoon/ufoint.c`). Track constants likewise (N3).

## 5. Functions

| Id | Original | Rust item | Kind | Contract | |
|---|---|---|---|---|---|
| F1 | `func_800FCFB0` | `Music::want_aux_track` | ported | C1 | fixed |
| F2 | `func_800FD2A0` | `Music::choose_track_variation` | ported | C2 | fixed |
| F3 | `func_800FDBB8` | `Music::want_phase_track` | ported | C3 | fixed |
| F4 | `func_800FDC58` | `Music::update_theme` | ported | C4 | fixed |
| F5 | `func_800FB968` | `Music::update_tracks` | ported | C5 | fixed |
| F6 | — | trait `ThemeEnvironment` | new | C4, C2 | fixed (methods), preferred (names) |
| H1–H7 | parts of F2, F4, F1 | private helpers (§6) | | | preferred |

Signatures (as in the scratch crate; in the port inherent `impl Music` in theme.rs and tracks.rs):

```rust
impl Music {
    /// Wants `track` in aux slot `slot` this frame: applies the record to the track if the slot has it,
    /// else takes the free slot, starts the track if it is not playing and counts it. Panics for a slot
    /// of 3 or more, a record outside the table, and at a tempo of 0 (C1).
    #[doc(alias = "func_800FCFB0")]
    pub fn want_aux_track(&mut self, env: &mut dyn MusicEnvironment, slot: usize, track: i32,
                          entry: ThemeEntryRef, variant: bool, fade_time: f32);
    /// The variation of the level's mode for the position: may want aux tracks, select a record,
    /// set the ambient sources. Panics as `set_ambient_source` and F1.
    #[doc(alias = "func_800FD2A0")]
    fn choose_track_variation<E, R>(&mut self, sources: &mut SoundSources, ctx: &mut Context<'_, E, R>,
                                    position: &Vec3, variant: bool)
        where E: sfx::Environment + MusicEnvironment + ThemeEnvironment, R: RomSource;
    /// Wants the phase's track, if the phase has one, and selects the record that goes with an aux
    /// track. Panics for a phase behind the table.
    #[doc(alias = "func_800FDBB8")]
    fn want_phase_track(&mut self, env: &mut dyn MusicEnvironment, variant: bool);
    /// The theme's per-frame update (C4). The original's argument is never read: no parameter (O5:
    /// nothing to keep; the specification passes any word).
    #[doc(alias = "func_800FDC58")]
    pub fn update_theme<E, R>(&mut self, sources: &mut SoundSources, ctx: &mut Context<'_, E, R>)
        where E: sfx::Environment + MusicEnvironment + ThemeEnvironment, R: RomSource;
    /// The track manager's per-frame update (C5).
    #[doc(alias = "func_800FB968")]
    pub fn update_tracks<E, R>(&mut self, sources: &mut SoundSources, ctx: &mut Context<'_, E, R>)
        where E: sfx::Environment + MusicEnvironment + ThemeEnvironment, R: RomSource;
}

/// What the theme's update needs beyond `sfx::Environment` and `MusicEnvironment`.
pub trait ThemeEnvironment {
    fn roster_player_count(&mut self) -> i32;           // func_80090200
    fn main_player_medium(&mut self) -> i32;            // func_8008FF94, the value as it is
    fn main_player_position(&mut self) -> Vec3;         // func_8008FE68 (O6: returned)
    fn section_at(&mut self, point: &Vec3) -> i32;      // _gcmapsects_entrypoint_7, -1 for none
}
```

Reused, not new: `sfx::Environment::frame_delta` (each `func_800D8FF8` call is one call, in order), `current_camera_submerged` (`func_800A5490`), `zone_lookup` with `&mut theme.zone_group, &mut theme.zone_volume` (`func_800CCEF4`), `zone_group_kind` (`func_800CBBE0`, called twice where the C does), `zone_group_flag` (`func_800CBC00`); `MusicEnvironment::progress_flag` (`func_800DA298`). Direct calls: `remap_clamped`, `vec3::distance`, `geometry::is_point_in_sphere` (centre = the position, as the C passes it), `min_f32`; the existing `Music` methods named in C1–C5 (`start_track_at` as its doc says for `func_800FC688`, `fade_track` as for `func_800FCAE0`, `apply_ducks(env, retry_before != 0)`). `roster_player_count` is not `sfx::Environment::player_count` (that is `func_800F5310`, another function).

## 6. The cut

- **Files:** F1–F4 and H1–H7 in `music/theme.rs` (the theme state family); F5 in `music/tracks.rs` (the track manager). `ThemeEntryRef`, `PhaseTrack`, `ThemeEnvironment` in theme.rs. If theme.rs passes about 900 lines, the update (F2–F4, H1–H6) may go to `music/theme_update.rs` (one level below the mapped module, allowed by `check_mapping.py tree`) [preferred].
- **F4 (179 lines)** calls, in this order: the early returns and the countdown inline; H1 `select_by_zone(env, &position, variant)` (the zone lookup and its switch); F2 if the mode is not 0; F3; H2 `stop_unwanted_aux_tracks(env)`; `apply_ducks`; H3 `apply_selected_entry(variant)` (the reapply test, the retry, the channel and tempo calls); H4 `refresh_theme_volume()`.
- **F2 (211 lines)** is one `match` on the mode; H5 `follow_section(env, &position, variant, mode)` holds modes 17–19 (the section lookup and their three inner switches); H6 `step_blend(env, &position)` holds mode 15. The ambient modes stay arms of the match.
- **F5 (112 lines)** is three loops; each may become a private helper (`blend_pairs`, `apply_mutes`, `step_fades`) [preferred].
- **Repeated block:** F1's tempo-and-channels block (4×) → H7 `apply_entry_to_track(track, &ThemeEntry, variant, fade_time)`; O7 checked (C1-a). H3 has the reverse order (channels first, tempo scaled by the factor, failures counted): not merged. The two volume loops of H4 (value or 0) are one loop with the value chosen first.
- Signatures of H1–H7 are in the scratch crate.

## 7. Idioms

- F2's mode `s16` and F4's zone-kind switch are `match` on the raw value with `_ => {}` justified by O2: the original has no default and leaves everything alone for other values (no closed set: the mode is a ROM column).
- The aux slots are visited in ascending order (H2, H4); H2 reads the count once before its loop, as the C.
- F5's pair blend: order as the original (difference, times 0.05, added), per component.
- `variant` is a `bool` everywhere (O1: only tested; F4 builds it from the medium test).

## 8. Names

| Id | Original | Name |
|---|---|---|
| N1 | `func_800FCFB0` / `FD2A0` / `FDBB8` / `FDC58` / `FB968` | `want_aux_track` / `choose_track_variation` / `want_phase_track` / `update_theme` / `update_tracks` |
| N2 | `D_80123E84`, `F68`, `FC8`, `4004`, `4010`, `401C`, `4028`, `4034`, `4040`, `4064`, `4124`, `419C`, `41CC`, `41D8` | `ThemeEntryRef::BASE`, `REGION_SIDE`, `ZONE_LAYER`, `SECTION_PLAIN`, `WITH_LAYER`, `SECTION_LAYER`, `SECTION_RETURN`, `SECTION_MODE_NINE`, `SECTION_MODE_SIX`, `ZONE_KIND_NINE`, `ZONE_KIND_SIXTEEN`, `ZONE_KIND_FIFTEEN`, `BLEND_FULL`, `BLEND_PARTIAL` (provisional, Q-7L-3) |
| N3 | tracks 0x4B, 0x4A, 0x47, 0x4F, 0x50, 0x8D, 0x9A | provisional `SECTION_LAYER_TRACK`, `HEIGHT_LAYER_TRACK`, `ZONE_LAYER_TRACK`, `LAGOON_TRACK`, `LAGOON_UFO_TRACK`, `BLEND_TRACK`, `TOWER_TRACK` (Q-7L-3) |
| N4 | `D_801359FC`, `D_80135A04`, `D_80135A08`, `D_80135A1E`, `D_80135A44` | `countdown`, `selected_entry`, `applied_entry`, `returned_by_section`, `blend` |
| N5 | `D_801241E4`, `F4/200/20C`, `218`, `224` | `variation_rectangle`, `variation_points`, `blend_centre`, `phase_tracks` |
| N6 | `func_80090200`, `func_8008FF94`, `func_8008FE68`, `_gcmapsects_entrypoint_7` | `roster_player_count`, `main_player_medium`, `main_player_position`, `section_at` |

Vocabulary: "record" (one entry of the table), "select" (`D_80135A04`), "apply" (`D_80135A08`), "aux slot", "variant" (the under-water form of a record).

## 9. For the specification and the adapter

- **State words:** `D_801359C0` as the existing spec of theme.toml, plus +0x3C; `D_80135A04/08` as pointers derived from `ThemeEntryRef` (`D_80123E84 + 12 × index`, 0 for `None`); a pointer word outside the table is not a valid state (the adapter returns `harness::undefined`); `D_80135A1E` 0 and 1 (every writer stores 0 or 1, O1); `D_80135A44` with specials -0.01, 0, 0.49, 0.5, 0.99, 1.0, 1.01.
- **ROM:** the 72 records of `D_80123E84` (53 more `[[rom]]` entries than today), `D_801241E4` (4 floats), the four points, the 23 phase records.
- **Bands:** the position's y around 2000; the rectangle's four edges and the diagonal; the distances 2500/3500/5000 (points at those distances); the sphere radius 1750; the slot's elapsed around 1.0 and 600; tempo -1, 0 (C1-a, C4-a stop), 1, 0x7FFF; tempo factor 0, 1, 1e30 (C4-a b); `retry` 0, 1, 2; `aux_count` -1, 0, 1, 3; mode specials every value 1, 5–23, 0, 2, 24, -1; section byte 0–4, 5; phase 0, 22, 23 (stop); zone kind 0–17 and the flag 0/1.
- **Stubs:** the ThemeEnvironment methods and the sfx/Music environment methods above, with the medium returning 2 and others; `func_800DA298` random_bool (O13); `func_800CCEF4` writes the two cache words and returns random_bool.
- **Allowed (run for real):** the ported `Music` methods, bt_core maths, `func_800FEDC4` and the slot functions.
- **Unit tests:** the countdown has no reader; a test that it is lowered only while above 0.

## 10. Considered and rejected

- A raw `u32` address for `D_80135A04/08` (today's `applied_entry`): rejected by O14.
- One `None` for both "entry index -1" and "zone not flagged": only the first is a none test (O4); the second always selects.
- An enum for the variation mode: rejected by O2 (ROM column, no default).
- Merging H7 with H3: their orders differ (O7).
- Keeping `func_800FDC58`'s parameter: it is never read; keeping it would be a dead parameter.
- Adding the four player/section methods to `MusicEnvironment`: rejected [preferred], it would force every existing implementor to grow; a trait of its own is narrower.

## 11. Open questions

- **Q-7L-1 (blocks T1, T3, the spec).** The theme table has 72 records up to `D_801241E4`, not 19: the zone kind and the level's entry index reach past 19, and the named symbols after it are records of the same shape. Options: (a) one table of 72 (`MusicTables::theme_entries`, spec and docs updated); (b) several tables by symbol. Recommendation (a). Assumed: (a).
  **Answered (2026-12-19):** (a), one table of 72 records; spec, `theme.toml` and the `MusicTables` doc follow.
- **Q-7L-2 (naming, existing fields).** `Music::paused`, `TrackSlot::paused` and `set_paused_pair` hold what `func_800A5490` gives: "the current camera is under water", not a pause. Options: rename to `submerged` (with the docs) in this unit, or leave. Recommendation: rename in this unit. Assumed: the plan's new code says "submerged" in docs and uses the existing names.
  **Answered (2026-12-19):** rename to `submerged` (with the docs) in this unit.
- **Q-7L-3 (names).** The record constants (N2), the track constants (N3) and the flag 0x9F0: the code gives the situation, not the meaning. Recommendation: accept the provisional names; the author renames when the tracks are known.
  **Answered (2026-12-19):** the provisional names; the author renames when the tracks are known.
- **Q-7L-4 (domain, G latent).** The original indexes without checks: aux slot from the phase table, the phase (0..22), the zone kind and the entry index into the table. The port panics outside. Recommendation: keep the panics and list them as latent in the report; narrow the spec's phase and slot to the table's range (O5).
  **Answered (2026-12-19):** the port panics; listed as latent in the report; the spec narrows phase and slot (O5).
- **Q-7L-5 (shadow, against the deferred register).** See the Group report.

## 12. Checks

- [x] C of all five read in full; each function once in §5.
- [x] Stop points and wraps filled, "none" checked.
- [x] Bands and specials (§9).
- [x] Table pointers cite O14.
- [x] Flags/sentinels cite O1/O4/O2.
- [x] No `&mut` output; C1-a, C4-a with stopping inputs.
- [x] Existing types reused (`ThemeEntry`, `AuxSlot`, `ThemeState`, `MusicTables`, sfx environment); looked in `bt-audio/src/music*.rs`, `sfx.rs`, `bt-core/src/math`.
- [x] Long functions have helpers; at most 6 parameters.
- [x] No values of initialised data; no quoted C.
- [x] Declarations compile (`scripts/check.sh`, 2026-12-19).
- Not checked: the stop points inside `set_channel_mask` and `ramp_tempo` (existing, verified code).

---

## Group report

### Per unit

| Unit | Plan | Functions | Planned | Merged | Split | Deferred | Dropped | Exceptions to O6/O7 | Declarations |
|---|---|---|---|---|---|---|---|---|---|
| music theme | `music_theme.md` | 5 | 5 | 0 | 0 | 0 | 0 | O7/O9 C1-a, O9 C4-a | compiled |
| mirror | `effects_mirror.md` | 2 | 2 | 0 | 0 | 0 | 0 | O9 C2-a | compiled |
| environment map | `lighting_environment_map.md` | 1 | 1 | 0 | 0 | 0 | 0 | O6 note C1-a (offset returned), O9 | compiled |

Shared types: none across units. `ScratchBuffers` (bt_render::model::skinning) gains a slot-1 buffer (environment map); `Address` (bt_render::gfx) gains `Mirror(MirrorList)` (mirror). No interface plan applies.

### The true list and how it was made

`B/workers/p7/g7_L/scripts/true_list.py`: every target of `mapping/core.toml` and `overlays.toml` whose module is a lower crate or `none::*`; `functions = "all"` expanded with the decomp's parser (the source of `tools/extract_facts.py`, as `check_mapping.py decomp`), minus the TU's listed functions; each function marked ported (the `#[doc(alias)]` index of `check_mapping.py`), deferred (`mapping/deferred.toml`, waits checked by hand) or open. Result: 51 open lower-crate functions (37 listed, 14 from "all"), plus 14 deferred. Two of the 51 are ported after all: `func_800EFDE8` and `func_800F059C` carry their aliases in the form `#[doc(alias = "a", alias = "b")]`, which the index's regex does not match (Q-7L-8). So 49 open, 14 deferred.

| Group | Functions | Outcome |
|---|---|---|
| music theme (deferred 4 + 1, waits over) | `func_800FCFB0`, `FD2A0`, `FDBB8`, `FDC58`, `func_800FB968` | planned |
| mirror (deferred, step over: the frame driver holds the list) | `func_800BC8F8`, `func_800BC948` | planned, harness need Q-7L-M1 |
| environment map (deferred, waits over in effect) | `func_8010F070` | planned; `deferred.toml` waits for `func_80100480`, which never gets an alias (Q-7L-E1) |
| shadow (deferred, ready by its step) | `func_800A5DB0`, `A6250`, `A69F0`, `A6B24` | not planned: game state and callers (Q-7L-5) |
| gfx frame draw (deferred, waiting) | `func_800A73F4`, `func_800A7840` | not planned: `func_800A9AA4` has no alias; game side |
| bt_core::memory (13) and bt_core::collections (19) | heap_*, `func_8001B668…B7F0`, `func_80100480`; the 19 of `vector.c` | dropped by design (D-20, equivalence tables in memory.rs and collections); `heap_bytes_free()` exists without an alias (Q-7L-6) |
| bt_rom::read (3) | `func_80012F60`, `F6C`, `func_800131C0` | PI queues and manager: platform (Q-7L-7) |
| bt_rom::verify `do_crc_check`, bt_rom::compression `func_801168F0` | | dropped (D-21; huft buffers are owned) (Q-7L-6) |
| bt_input::mapping (2) | `__get_button_data_ptr`, `__get_stick_data_ptr` | field accesses (Q-7L-6) |
| bt_render::model (6), particles (1), music (1), mesh_groups (1), zones (1) | `func_800DBB5C`, `DBB64`, `DC060`, `DF874`, `func_80106A20`, `106A60`; `func_800BABB0`; `func_800FCD5C`; `glidmake_entrypoint_4`; `glzone_entrypoint_1` | empty, defragmentation or `heap_free` wrappers: dropped without alias (Q-7L-6) |
| bt_core::math (2) | `func_800EFDE8`, `func_800F059C` | ported (`vec3::reflect`); the alias form is invisible to the index (Q-7L-8) |

### Deferred and why

Shadow (Q-7L-5): the four functions read and write the shadow actor's fields and the player/backpack, and their callers are bt-game-core's `ShadowServices`. Gfx frame draw: waits for `func_800A9AA4` (no alias) and is the game's frame. Everything else of the list is planned or dropped.

### Part B (`none_check.md`)

48 targets (41 `replaced_by_std`, 7 `matching_artifact`; two TUs have two `replaced_by_std` targets; core1bss2.c has no function), 136 functions (126 + 10), all checked against C and callers. `none` holds for all, with no strict exception. Two functions do more than memory upkeep, and the port already covers both: `func_800A71E0`'s deferred releases are kept by both callers, and `func_800D1510`'s reset is kept at the game start. Alias finding: `heap_largest_free` carries an alias on `bt_core::memory::largest_free_block`. The mapping is right and the alias is wrong: the module's own table says dropped, and the alias was probably meant for `heap_bytes_free` (Q-7L-B1). Side finding: the owner of `D_80127614` (1EE7920) is `overlays/su/quiz.c` (Q-7L-B2). Caveat for scratch-buffer users (Q-7L-B3).

### Open questions (all)

Q-7L-1 … Q-7L-8 (this plan), Q-7L-M1 … Q-7L-M3 (`effects_mirror.md`), Q-7L-E1 … Q-7L-E3 (`lighting_environment_map.md`), Q-7L-B1 … Q-7L-B3 (`none_check.md`): 17 in all. Recommended mapping and tool edits: Q-7L-5 and Q-7L-7 (move targets), Q-7L-6 (the 46 lower-crate functions dropped by design without an alias), Q-7L-8 (the index's regex), Q-7L-E1 (`deferred.toml`), Q-7L-B1 (the aliases).

- **Q-7L-5 (shadow → game).** The four shadow functions of core2/1E7F6A0.c are mapped to `bt_render::effects` but their state is the shadow actor and their callers are the game. Options: move the target to `bt_game::subsystems::effects` (beside `ShadowServices`), or keep in bt_render with a shadow environment. Recommendation: move. Not planned here.
  **Answered (2026-12-19):** move the four to `bt_game`, beside `ShadowServices` (which lives in `bt_game_core::actors::player::effects::shadow`, not `subsystems::effects`); by the hygiene unit (regex, aliases, mapping; one porter unit with the gate).
- **Q-7L-6 (mapping hygiene).** 46 lower-crate functions are dropped by design but carry no alias, so the count shows them open: the 13 of `bt_core::memory` (among them `heap_bytes_free`, which exists as a function without an alias), the 19 of `vector.c` under `bt_core::collections`, and 14 others (`do_crc_check`, `func_801168F0`, the two input helpers, the six model functions, `func_800BABB0`, `func_800FCD5C`, the two `gl` entry points). Options: move them to `none::replaced_by_std` / `none::matching_artifact` targets, or add aliases on the replacing items. Recommendation: `none::*` for all but `heap_bytes_free`, which gets its alias. (The three `bt_rom::read` functions are Q-7L-7.)
  **Answered (2026-12-19):** `none::*` for all 46 but `heap_bytes_free`, which gets its alias; by the hygiene unit (regex, aliases, mapping; one porter unit with the gate).
- **Q-7L-7 (platform).** `bt_rom::read`'s three PI functions (two queue addresses, the PI manager's start) are OS glue: move to `bt_platform::os`. Recommendation: move.
  **Answered (2026-12-19):** move to `bt_platform::os`; by the hygiene unit (regex, aliases, mapping; one porter unit with the gate).
- **Q-7L-8 (tool).** `tools/check_mapping.py`'s `ALIAS` regex matches `#[doc(alias = "a")]` and `#[doc(alias("a", "b"))]`, not `#[doc(alias = "a", alias = "b")]`. 23 attributes of that form in `crates/` hide 46 names from every count (2 in bt-core, 44 in bt-game-core: `party/duo.rs`, `dialog/zoombox/record.rs`). Options: teach the regex the comma form, or rewrite the 23 attributes. Recommendation: the regex (one line), and a unit test for the three forms. List: `B/workers/p7/g7_L/scripts/comma_alias.py`.
  **Answered (2026-12-19):** fix the regex for the comma form, with a unit test of the three forms; by the hygiene unit (regex, aliases, mapping; one porter unit with the gate).

### Documents read in full

The brief; the planner brief (below the rule); `tools/check_mapping.py`; `bt-core/src/memory.rs`; `bt-audio/src/music/theme.rs`, `bt-render/src/effects/mirror.rs`, `bt-render/src/lighting/environment_map.rs`; PORTING_GUIDE §3 and §6. In part: ARCHITECTURE §2, VERIFICATION §3 (outcomes, hardware table), `tools/extract_facts.py`, `music.rs`, `tracks.rs`, `slots.rs`, `ambient.rs`, `sfx.rs` (environment), `skinning.rs`, `point_transforms.rs`, `camera/current.rs`, `draw.rs`, `geometry.rs`, `deferred.toml`. STAGE_F_RECORD.md: not needed (no unit touches the actors).

### Not done

Nothing in scope is left. Not checked: the decomp's assembly for the music unit (the C was enough); the mips-runner's music adapter (only named in §9).
