# Wave 2: reconciliation of the sheets with the author's decisions (2026-12-22)

Pass of CRITERIA §9a over the 8 sheets of wave 2 (crate `bt_assets`, commit
`785dd32`), every finding of every severity (0 bug, 2 major, 20 minor,
19 nit). Sources read: `wave2/REVIEW_LIST.md` (whole), `wave3/DECISIONS_CATALOG.md`
(whole), `wave3/REVIEW_LIST.md` (status, general sections, "Before wave 4" and
every line that names `bt_assets`/`bt-assets`), `docs/ARCHITECTURE.md` decision
log (D-1 to D-27), `docs/DEVIATIONS.md` (general sections and every row of
`bt_assets` and its TUs).

Counted as a decision: an entry the author answered or accepted (the
catalogue's "accepted by the author" / "decided (author)", the decision log's
`accepted`, a wave-3 commit that carries out an answer). The bold "Decision"
items of `wave2/REVIEW_LIST.md` are the porters' and the coordinator's choices
put to the author; that list records no answer to any of them, so they count
as open (see the last section).

## Withdrawals

None. No finding asks for what an author's decision rules out, so no file
grade and no module grade moves.

| Unit | File:line | Old tag | Decision (source) | File grade before | After |
|---|---|---|---|---|---|
| (none) | | | | | |

## Units with no change

Every unit: only the `Reconciled:` line was added.

| Unit | Module grade | Worst file |
|---|---|---|
| `bt_assets` | 1.0 | `lib.rs` 1.0 |
| `bt_assets.anim` | 2.0 | `anim.rs` 2.0 |
| `bt_assets.cache` | 2.0 | `cache/aged.rs` 3.0 |
| `bt_assets.level` | 1.5 | `level/stream.rs` 1.5 |
| `bt_assets.model` | 2.0 | `model.rs` 2.5 |
| `bt_assets.sound` | 2.0 | `sound.rs` 2.0 |
| `bt_assets.text` | 1.5 | `text/dialog.rs`, `text/strings.rs` 1.5 |
| `bt_assets.texture` | 1.5 | `texture.rs` 2.0 |

## Decisions that touch wave 2 but no finding

- D-26 (ARCHITECTURE): `bt_assets` re-exports `RomSource`; the `bt_assets` sheet praises it, nothing asks against it.
- D-20, D-23 (ARCHITECTURE): heap and defragmentation replaced, what the game sees of the caches ported; the cache and sound sheets build on it (the `Entry::pins` question of the cache sheet cites them), no finding asks to port what they drop.
- D2 (wave 3 catalogue, accepted 2026-11-12/13): bytes kept only for the oracle's comparison go to the adapter unless they travel with moved elements. It answers the two 4.13 questions, which are notes, not findings: `SoundBanks::header_rest` (sound) and, in part, `Entry::pins` (cache; `pins` is written by ported entry points, so D2 does not settle it alone).
- D18 (b) (wave 3 catalogue, accepted 2026-11-12): fields stay `pub` where the adapters build the state. Bears on the level sheet's note on `Reader::seek`/`set_peeked`, which is a note, not a finding.
- D-21 (ARCHITECTURE): where code lies in the ROM is a code constant (layout knowledge, R-1.1, R-1.10). Supports the reading of the sound sheet's header note on `INSTRUMENT_TABLE_ROM`/`SAMPLE_DATA_ROM`; that note is not a finding.
- wave 3 REVIEW_LIST, commit 135 (pool limits from the ROM): settles the wave-2 R-1.10 question on the sound pools; the sound sheet already praises `PoolLimits::from_words`.
- DEVIATIONS §1 rows of `bt_assets` (texture/font accessors return `None`; `glrtc`, `db` overlays, `db/tex`, wave cache, aged cache, `gs/maker`, `gl/dialog`, `gl/dbstring`, `1EB9940.c`): behaviour decisions; no finding asks to change one. The `dbvpl_entrypoint_0` row (the only caller gets a section with a count; 41 models hold an offset at `+0x2C`) touches `vpl.rs:48` without ruling it out: it confirms that two meanings of the word exist, which the finding asks to state.

## Open questions of the author's that touch a finding

- `model.rs:162` (major): wave 2 REVIEW_LIST, "Decision (R-5.1)": eight sections, the halfword at `+0x0A` and the float at `+0x48` named by offset; the porter offered the status `in_progress`. No answer recorded. If the author accepts it, the major would be withdrawn and `model.rs` would go from 2.5 to 2.0 (module grade stays 2.0).
- `cache/aged.rs:84` (major): wave 2 REVIEW_LIST, kind constants named after the table type "since what the types are is open (Q)". No answer recorded; even accepted, it would cover the names, not the integer type the finding is mainly about.
- `model.rs:406` (minor): wave 3 REVIEW_LIST (156, 163): bit 0 of the vertex count word, "should `VertexList` carry it?", asked by three units; open.
- `texture.rs:255` (minor): wave 2 REVIEW_LIST, Q "first font halfword = glyph count?"; open.
- `sound.rs:193` (nit): wave 2 REVIEW_LIST, `NO_FREE_SLOT` a panic the adapter maps to undefined rather than a `Result`; a porter's choice without an answer, and it does not say why the message is a `pub const`.
- `cache/slots.rs:88` (nit): wave 2 REVIEW_LIST, `func_800D5B24` ported as a flag with no effect because the flag is a compared state word; open, and silent on `bool` versus `u8`.
- `cache/aged.rs:111` (nit) and `cache/aged.rs:164` (minor): wave 2 REVIEW_LIST, "stale entries are state", all 136 and 130 entries kept, "to confirm". Both findings already keep the stale entries; nothing to withdraw whichever way it is answered.

Could not decide: whether the author accepted the rest of the wave-2 review list as a whole. The wave-3 list carries only one item "from earlier" as open (`WaveSource` versus the re-export, since settled by D-26), which may mean the others were settled at the end of wave 2. No answer is written down, though, so by the brief none of them was counted as a decision.
