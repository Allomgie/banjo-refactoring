# Mapping pipeline

How `mapping/core.toml` and `mapping/overlays.toml` were produced: the scripts,
the agent prompts, the raw results of every classification batch, and the notes
taken while consolidating them. Nothing here is needed to read or use the
mappings. It exists so the mapping can be rebuilt or extended later (for
example when the overlay matches are published, or for the planned type catalogue).

This folder contains no ROM data, no assembly and no decompiled C. It holds only
scripts, prompts and the classifications as text.

## Layout

| Path | Contents |
|---|---|
| `scripts/` | The pipeline steps (below) |
| `prompts/` | Target taxonomy and the prompt templates given to the classification agents |
| `results/core/` | Raw agent results for boot/core1/core2, 17 batches |
| `results/overlays/` | Raw agent results for the overlays, 34 batches |
| `results/asm_review/` | Raw results of the review of the 238 overlay functions that were still assembly, 11 batches |
| `notes/` | Cross-cutting observations collected per batch (input for `docs/ARCHITECTURE.md` §4) |
| `data/` | Batch splits, the non-C units, the list of functions without C, the per-TU list of asm-only entries |

## Steps

All scripts work in one work directory `W` outside the repositories. They never
write into the decomp checkout. Paths in the old prompts point at the cloud
scratch directory that was used at the time.

1. **Facts:** `python3 tools/extract_facts.py <decomp> W/facts` (core) and,
   for overlays, `... --overlays W/assembled W/ofacts`.
2. **Assemble overlays:**
   `scripts/assemble_overlays.py W <decomp> <perfect_matches>` builds
   `W/assembled` and `W/ovl_index.json` from the author's local matches.
3. **Classify:** one agent per batch (`data/batches.json`, `data/obatches.json`)
   with the prompts in `prompts/`. The outputs go to `W/results/`, `W/oresults/`
   and `W/aresults/` (copies are in `results/`).
4. **Core consolidation:**
   - `scripts/refine.py W` writes `W/final/all.json`.
   - `scripts/core_fixes.py W` and `scripts/core_fixes2.py W` apply the
     corrections found later. Each runs once, in that order.
   - `scripts/build_toml.py W <decomp> mapping/core.toml` (needs `W/non_c.json`
     and `W/batches.json` from `data/`).
5. **Overlay consolidation:**
   - `scripts/ovl_refine.py W` writes `W/final/overlays.json`.
   - `scripts/apply_asm_review.py W` writes `W/final/overlays_reviewed.json`.
   - `scripts/ovl_overrides.py W` applies facts confirmed by the author.
   - `scripts/build_ovl_toml.py W <decomp> mapping/overlays.toml`.
6. **Render:** `python3 tools/gen_tu_map.py`.

The scripts are working tools, kept as they were used, not a polished
interface. When the overlays are published upstream, the cleanest route is to
rerun steps 1 and 3 on the new decomp commit and to diff the results against
the current mapping.
