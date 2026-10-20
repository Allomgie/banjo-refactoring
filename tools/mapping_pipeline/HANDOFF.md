# Handoff: state of the planning work (2026-10-20)

Starting point for a new session that continues the work begun in a cloud
session. Read this, then `README.md`, `docs/ARCHITECTURE.md` and
`docs/RULES.md`.

## Working agreements with the author

- The author writes in German. Answer in German; project documents stay in
  English.
- Work only in `Allomgie/banjo-refactoring`. The decomp repository
  `Allomgie/banjo-tooie` is **read-only**: no commits, pushes or other traces.
  The same goes for the author's other repositories.
- Nothing from the ROM, no assembly and no decompiled C goes into this
  repository (R-1.1). If the author uploads such material temporarily (for
  example as a ZIP on the branch), work from a copy outside the repository.
  Remove the upload with a force push **as soon as it is no longer needed**, not
  at the end.
- The port is equivalent, not identical (RULES §0). It is verified by
  differential fuzzing, not byte-matching.

## Done

- **Core:** all 257 C TUs of boot/core1/core2 are mapped (`mapping/core.toml`,
  `docs/TU_MAP.md`).
- **Overlays:** all 851 overlay TUs are mapped (`mapping/overlays.toml`,
  `docs/TU_MAP_OVERLAYS.md`, `docs/tu_map/`).
  - The function bodies came from the author's local matches (96 % coverage).
  - The 238 functions that were still assembly were reviewed from their `.s`
    files and the author's partial C attempts (`asm_review` entries).
- **Documents:** `docs/ARCHITECTURE.md` (findings §4.1–4.20, open questions
  Q-1–Q-15, decisions D-1–D-11) and `docs/RULES.md`.
- **Pipeline:** scripts, prompts, raw results and notes in this folder.
- **Confirmed by the author:** game mode 1 is the cut mode "Bottles' Revenge".

## Next step (agreed in principle)

**Type catalogue.** Go through the headers (351 files, about 137
struct/union/enum definitions) and the many TU-local `typedef struct`s (1,153 in
the core `.c` files, more in the overlays). Build `mapping/types.toml`:

- one canonical type per real structure (Actor, PlayerState, …), its owning
  module, known fields with offset and meaning, and all local partial views as
  aliases;
- the constants in `gameflags.h`, `maps.h`, `jiggies.h`, transformations, item
  ids and message codes as enums, with wrong or missing names flagged (e.g.
  `maps.h` 0xC9–0xCE);
- a rule in RULES.md: every Rust type has a catalogue entry, and local partial
  views never become their own type.

Before starting, check with the author whether to use the local overlay matches
(on the author's PC) for the overlay-local types.

## Waiting on the author

The decisions D-8 to D-11 and the open questions Q-9 to Q-15 in ARCHITECTURE.md.
