# Wave 3: reconciliation of the R1 sheets with the author's decisions

Date: 2026-12-22. Criteria §9a. Reviewed commit `785dd32`.

Sheets read: the 14 `R1.md` sheets present under `sheets/wave3/` (`bt_audio`, `bt_audio.engine`,
`bt_audio.music`, `bt_audio.sfx`, `bt_render`, `bt_render.animation`, `bt_render.camera`,
`bt_render.effects`, `bt_render.gfx`, `bt_render.lighting`, `bt_render.model`, `bt_render.occlusion`,
`bt_render.particles`, `bt_render.sprite`). The brief speaks of 15 units; no fifteenth sheet exists
in the directory.

Sources: `wave3/DECISIONS_CATALOG.md` (D1 to D23), `wave3/REVIEW_LIST.md` (status section and the
sections from "Open decisions from earlier" to the end), `wave2/REVIEW_LIST.md` (the R-5.1 section
names of `bt_assets::model`), `docs/ARCHITECTURE.md` (decision log), `docs/DEVIATIONS.md` (general
sections and the `bt_audio`/`bt_render` rows).

How the catalog was read: rows D2, D4, D6, D9 and D18 record the author's acceptance themselves, D3
is "decided (author)". For the other rows the status section of `wave3/REVIEW_LIST.md` records the
merge "after your OK to the catalog" with only D2's new recommendation left open (accepted
2026-11-13 in its row). The recommendations of all rows are therefore taken as accepted. Three rows
still say "Unchanged until decided" in their "Meanwhile" column (D12, D15, D19); see the open
questions for what changes if D15 is not decided after all.

`docs/DEVIATIONS.md` records behaviour (bugs of the original, B-10); no row rules out a finding of
the sheets. The latent empty-string panic in `kerned_text.rs:224` has no row there.

## Withdrawals

| Unit | File:line | Old tag | Decision (source) | File grade before | File grade after |
|---|---|---|---|---:|---:|
| bt_audio.music | `crates/bt-audio/src/music.rs:260` | major | D18 (b): the four per-slot arrays stay where the original has them (DECISIONS_CATALOG, accepted by the author 2026-11-12) | 2.5 | 1.5 |
| bt_audio.sfx | `crates/bt-audio/src/sfx.rs:390` | minor | D5: the five flag bytes of `SoundSource` stay bytes, readers through `sounds_behind()` and `bool` parameters (DECISIONS_CATALOG; catalog OK in REVIEW_LIST status) | 2.5 | 2.5 |
| bt_render.particles | `crates/bt-render/src/particles/flame.rs:172` | minor | D22: `frame` and `last_frame` stay two bytes, `cycles()` the one sentinel test (DECISIONS_CATALOG; catalog OK) | 2.0 | 1.5 |
| bt_render.sprite | `crates/bt-render/src/sprite/bitmap_font.rs:155` | minor | D13: the flag bytes of `TextStyle` stay bytes, read through predicates (DECISIONS_CATALOG; catalog OK) | 2.5 | 2.5 |
| bt_render.model | `crates/bt-render/src/model/settings.rs:483` | minor | D21 (b): `render_mode` stays an `i32`, the draw converts it and panics outside the table (DECISIONS_CATALOG; catalog OK) | 2.5 | 2.5 |

Narrowed, not withdrawn:

| Unit | File:line | Tag | Decision (source) | File grade |
|---|---|---|---|---:|
| bt_audio.engine | `crates/bt-audio/src/engine/seqplayer.rs:541`, now cited at `:1740` | minor (stays) | D15: `Oscillator::kind` and `amount` stay with their accessors (DECISIONS_CATALOG; catalog OK). Left: the settings' "kind 0 is none" sentinel | 2.0, unchanged |

Module grades: none moved. `bt_audio.music` stays 2.0 (line-weighted 2.09 before, 2.01 after;
worst file now `tracks.rs` 2.5); `bt_render.particles` stays 2.0 (1.90 before, 1.86 after); the
other three units with a withdrawal keep their file grades.

Lines added to "Across the module" or "Notes for the author" because they recommended what a
decision rules out or asked what a decision answers: `bt_audio.engine` (oscillator `amount`, D15),
`bt_audio.music` (per-slot arrays, D18b), `bt_audio.sfx` (camera out-parameters, D7),
`bt_render.sprite` (`bitmap_font.rs:155`, D13), `bt_render.particles` (4.13 question, D2),
`bt_render.effects` (`TransitionDescriptor::padding`, D2), `bt_render.model` (the status of its two
majors).

## Units with no change to a finding

- `bt_audio`, `bt_render`: crate roots, no finding, no decision.
- `bt_render.animation`: no decision applies.
- `bt_render.camera`: D1 and D19 apply to the unit; no finding asks for what they rule out.
- `bt_render.effects`: D2 and D14 apply; only a note answered (see above).
- `bt_render.gfx`: D20 and D-25 apply; no finding affected.
- `bt_render.lighting`: D1, D8, D9 apply; no finding affected.
- `bt_render.occlusion`: D2 (`Probe::reserved`) and D-20 apply; no finding affected.

## Decisions that meet a finding without ruling it out

- D17 (`TrackId` with `from_stored`, as its own step after the music rework): supports the major at `music/tracks.rs:166`; the step is not done at `785dd32`, so the major stays.
- D2 (bytes kept only for the oracle go to the adapter, except bytes that moves carry): supports the 4.13 minor at `sfx.rs:465` (`unused_flag`; sources are not moved) and the engine's 4.13 question; does not withdraw them.
- D6 (`VoiceHandle::owner(self)`, spec value -1 made 255): the minor at `sfx.rs:185` asks for `Option<VoiceHandle>` in the state, which D6 does not decide.
- D11 (shared emitter vectors kept, read through named views): the minor at `particles/emitter.rs:475` already keeps the storage and asks for typed writers.
- D10 (script opcodes `0x1B`, `0x2C`, `0x2D` stay inline for the trap order): the nit at `particles/script.rs:661` asks only for a shared target helper after the speed stores, which keeps both orders.
- D1 (module APIs return values; `bt_core::math` keeps its out-parameters): agrees with the 4.4 findings at `camera/current.rs:644`, `lighting/light_set.rs:366`, `model/bone_overrides.rs:300` and `model/actor_lighting.rs:154`.
- D-25 (the typed display list's `Address` names data): agrees with the minor at `gfx/address.rs:78`.

## Decisions that touch wave 3 but no finding

- D3, D4: pipeline and runner (compiled original, `harness::quietly`); no code under review.
- D7: kept out-parameters of the sfx camera queries; only a note of the sfx sheet (line added).
- D8: `PlayerLightQuery::active` stays a byte (`lighting/player.rs`); no finding.
- D9: `FloorTint::sample_floor_color` returns its `Vec3`; no finding.
- D12: `Emitter`'s live range stays `pub`; no finding.
- D14: `TransitionEnvironment::free_block` with an empty default body; no finding.
- D16: the fade start's store of the current event (`seqplayer.rs:1895`) kept; praised in the sheet.
- D18 (a): the progress flags return `bool`; no finding.
- D19: camera state fields stay `pub`, ported getters and setters kept; no finding.
- D20: the recommendation (narrow the specification, `usize` pane for `layout_index`) is not applied at `785dd32`; the gfx sheet praises the `i32` form and has no finding on it.
- D23: the sprite renderer's flag bytes and `combine_mode`; the reviewer already left them out.
- D-20: the defragmentations are empty methods (occlusion note).
- D-26: `bt_assets::RomSource` replaces `WaveSource` (`bt_audio::engine`); no finding.

## Open questions of the author's that touch a finding

- `wave2/REVIEW_LIST.md`, R-5.1: the eight header sections of `bt_assets::model` named by offset (`Section::AtOffset34` ...) are the porter's decision; the porter offered `in_progress`; no author's answer is recorded. Touches the major at `model/settings.rs:992`. An answer that keeps the offset names with the module `in_progress` would withdraw it: `settings.rs` 2.5 to 2.0 (one minor, three nits), module stays 2.0, worst file `geometry.rs` 2.5.
- `wave3/REVIEW_LIST.md` 146 and 164: model data as opaque `ModelAddress` words read in place, typed references into `bt_assets::Model` left for the handlers; never answered. Touches the major at `model/geometry.rs:402` (its module doc states the in-place reads as the porter's equivalence decision). Acceptance would withdraw it: `geometry.rs` 2.5 to 2.0; with the R-5.1 answer as well, every file of `bt_render.model` meets the target 2.0 (module stays 2.0, mean about 1.77).
- `wave3/REVIEW_LIST.md` 166, "the render context as two state words" (decision to check): touches the 4.13 minor at `model/draw.rs:171` (`RENDER_CONTEXT`). Acceptance would withdraw it; `draw.rs` stays 2.0.
- `wave3/REVIEW_LIST.md` 158, "`LetterboxSlots` extends `ViewSlots`" (decision to check): touches the minor at `gfx/split_screen.rs:657` (stub trait impl). Acceptance would withdraw it: `split_screen.rs` 2.0 to 1.5; module stays 1.5.
- `wave3/REVIEW_LIST.md` I17, "`func_800C54F0`: port it with the letterbox bars, or split the bar update out?": touches the minor at `camera/lens.rs:525`. An answer that keeps the bar update in the lens would withdraw it: `lens.rs` stays 2.0 (two minors, two nits); module stays 1.5.
- D15's "Meanwhile" column says "Unchanged until decided": if D15 is read as still open, the narrowing at `seqplayer.rs:1740` reverts to the reviewer's full text; no grade change.
- `wave3/REVIEW_LIST.md` 157 and 159 (meaning of the default mode flag, why the clock flag selects the intro's clock): touch the minor at `effects/transition.rs:558`; an answer names the flag, no grade change.
- `wave3/REVIEW_LIST.md` 160 (do the loaders hold the model's own vertex list; `VertexListRef` opaque on purpose): touches the nit at `model/mesh_groups.rs:502`; no grade change.
- Not recorded as a question, worth asking: whether the D11/D15 rule (keep slots another mode leaves behind, read through named views) also covers the sfx pitch slots. The major at `sfx.rs:405` asks for an enum and itself marks the oracle's need for the raw slots unconfirmed. If the author extends the rule, the major is withdrawn: `sfx.rs` 2.5 to 2.0, `bt_audio.sfx` 2.5 to 2.0 (line-weighted 1.91).
- No finding, for completeness: 164's "table dispatch as code (R-1.10): logic or ROM data?" concerns the `dispatch` match the model sheet praises; an answer "ROM data" would need a new review point, not a reconciliation.
