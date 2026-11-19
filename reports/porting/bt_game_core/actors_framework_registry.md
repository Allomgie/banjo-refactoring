## Findings: bt_game_core::actors::framework::registry, plan registry (step K0-g2: from overlays/ge/markersDll.c)

Wave 4a, step K0-g2: `gemarkersDll_entrypoint_0` as `KindRegistry::kind_of`.
`gemarkersDll_entrypoint_1` (an entrance number to its marker id) is not in
the step: it belongs to `world::transit` and the plan's F124, which the
rest porter of the plan or the transit unit ports (Q-g2-31).

| Original | Rust | File | Cases | Mismatches |
|---|---|---|---|---|
| `gemarkersDll_entrypoint_0` | `KindRegistry::kind_of` | `registry.rs` | 612 | 0 |

The oracle test `actors_framework_registry` ran green at the first run. The
kind of verification (`snapshot`) is confirmed.

### Cases, traps and mismatches

The function checks the id against 0xB6 and 0x546 and reads one entry of the
table. The ids drawn are 0 to 0xFFFF; the special values are both ends of the
check and their neighbours (0, 1, 0xB5, 0xB6, 0xB7, 0x545, 0x546, 0x547,
0x7FFF, 0x8000, 0xFFFF). No traps, no mismatches.

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| §9 of the plan ("4a: no oracle entry for F120, the table is not filled; unit tests assert ...") | an oracle entry for `KindRegistry::kind_of`, and the unit tests (the same cases) | the brief asks for a specification, an adapter and an oracle test per plan. The table's content is ROM content, so the specification does not use the game's table: it writes the table as a state block of 0x490 random words (0 to 0xFFFF, 0 being an empty entry), which the adapter reads as `KindRef(w)` (O14) and compares back as the word. The comparison covers the range check, the base and the indexing; wave 5 compares the lookup against the real registry | the specification's header |

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `gemarkersDll_entrypoint_0` | plan unclear | The table is declared `extern s32 *D_80800090_gemarkersDll[490]` while the check indexes 0x490 = 1168 entries (a DECOMP_NOTES row). The checks are `id < 0xB6` and `id >= 0x546` on a signed `int` |

### Assumptions

- **\[A\]** The oracle's table words are the kinds' places in the port's
  registry, drawn from 0 to 0xFFFF: the game's words are the addresses of the
  kinds' getters, which no case can hold as a `u16`. The mapping from a word
  to a kind is the adapter's identity; the port's lookup is compared on the
  structure of the table, not on the content.
- **\[E\]** The id is an `ActorId(u16)` (Q-g2-30): the original's results for
  ids below 0 or above 0xFFFF (NULL) cannot be asked in the port. The
  callers store ids in 12 and 16 bits.
- **\[E\]** The lookup is `checked_sub` on the id and `get` on the vector;
  there is no subtraction that can wrap. The wrapping form is equivalent for
  the table's length (an id below the first wraps to an index no table of
  1168 entries holds) and is one of the mutants judged so.

### Open items

The table's real length (1168) against the overlay's data is checked when the
registry is filled in wave 5.
