## Findings: bt_assets::text, text::dialog and text::strings (from core2/1EC0300.c, overlays/gl/dialog.c, overlays/gl/dbstring.c)

Ported: all 10 functions of the unit, in `crates/bt-assets/src/text.rs`
(`func_800E71B8`, the one function of `core2/1EC0300.c` that belongs to the
text module; the rest of that TU is `bt_core::util` and the standard library),
`text/dialog.rs` (`gldialog_entrypoint_0` to `_5`) and `text/strings.rs`
(`gldbstring_entrypoint_0` to `_2`), every item with its `#[doc(alias)]`.
Nothing is deferred; no function of the unit is without a caller.

Compared against the original in the MIPS runner (decomp `dd255b2`, the
developer's ROM): 3 specifications, 15 entries, 7,737 cases, 0 traps, 0
mismatches, 0 undefined cases. Specifications
`verification/specs/bt_assets/text.toml`, `text/dialog.toml` and
`text/strings.toml`; adapters `port_tests/src/assets_text.rs`,
`assets_dialog.rs`, `assets_strings.rs`, tests `port_tests/tests/assets_text.rs`,
`assets_dialog.rs`, `assets_strings.rs`. The ROM test of the crate
(`crates/bt-assets/tests/text_rom.rs`) checks all 560 text assets. The kind of
`core2/1EC0300.c` is confirmed `pure` for this function (it reads the text it
is given and nothing else; the auto-suggested kind was `pure` for the TU), and
that of the two overlays is `snapshot` (they work on the cache's and the dialog
library's globals), as suggested.

| Original | Rust | Spec | Cases | Traps | Mismatches |
|---|---|---|---:|---:|---:|
| `func_800E71B8` | `skip_alternate_marker` | `text.toml` | 500 | 0 | 0 |
| `gldialog_entrypoint_0` | `DialogState::language_index` | `dialog.toml` | 500 | 0 | 0 |
| `gldialog_entrypoint_1` | `has_alternate_marker` | `dialog.toml` | 500 | 0 | 0 |
| `gldialog_entrypoint_2` | `DialogState::reset` | `dialog.toml` | 500 | 0 | 0 |
| `gldialog_entrypoint_3` | `on_world_free` | `dialog.toml` | 500 | 0 | 0 |
| `gldialog_entrypoint_4` | `DialogState::open` | `dialog.toml` | 560 | 0 | 0 |
| `gldialog_entrypoint_5` | `DialogState::close` | `dialog.toml` | 502 | 0 | 0 |
| `gldbstring_entrypoint_0` | `acquire` | `strings.toml` | 560 | 0 | 0 |
| `gldbstring_entrypoint_1`, real tables, language 0 | `find_string` | `strings.toml` | 560 | 0 | 0 |
| `gldbstring_entrypoint_1`, `StringBank`, languages 0, 1, 2 | `find_string` | `strings.toml` | 513 + 513 + 513 | 0 | 0 |
| `gldbstring_entrypoint_1`, `StringBankRandom`, languages 0, 2 | `find_string` | `strings.toml` | 505 + 505 | 0 | 0 |
| `gldbstring_entrypoint_2` | `release` | `strings.toml` | 506 | 0 | 0 |

(The case counts are those of the last run; the cases are the special-value
combinations plus 500 random ones, or one per asset where an asset is an input.)

## Design

- **The dialog library is one value.** `DialogState` holds the three things the
  overlay's functions share: the language index, the cached asset that is open
  and its id. It is not the animation flag: the decomp declares the pair of
  words as a struct at `D_801275E0`, the symbol of the one-byte flag
  `bt_assets::anim::AnimationSettings` owns, but the words are `D_80127600` and
  the word behind it (the same memory as `D_801275E0 + 0x20`, in the unused
  `D_801275E8` area). `AnimationSettings` keeps the byte; no second copy of it
  exists.
- **The language is a setting.** `gldialog_entrypoint_0` is
  `DialogState::language_index`, a field that starts at 0; `open` takes the
  index from the state, `find_string` takes it as a value. In the oracle of the
  strings the original's call is a stub (below) and the adapter passes the
  stub's value.
- **A string table is the cached asset.** `acquire` gives the `AssetData`; the
  original returns the address one byte into it, and `find_string` works on the
  asset's bytes from their start, so that the table offsets (counted from that
  address) and the count byte in front of the entries need no pointer
  arithmetic. The result is a `StringRef` (offset and length).
- **The cache is the one of layer B.** `open`, `acquire`, `close` and `release`
  take the `AssetCache` and call `get`, `adjust_holds_of_last`,
  `adjust_pins_of_last`, `adjust_pins_of`, `adjust_holds_of` and `free_entry`.
  What the cache frees is returned (`Eviction`), as in the cache report.
- **`func_800E71B8` is `skip_alternate_marker`.** It gives the offset at which a
  text proper starts: 2 if the text begins with 0xFD 0x6A, else 0.

## What the oracle compares, and the test double

- **The cache runs for real**, as in `cache_load.toml`: the dialog and strings
  specifications have the fifteen state words of that specification (the 136
  entries, the 130 slots, the queues, the counters, the frame counter, the
  asset base and the table address as a ROM word), and the dialog library's own
  state as the sixteenth (the layout `DialogState`: a pointer and an id, placed
  at `D_80127600`, an absolute symbol of the link). The ROM reads are ROM-DMA
  stubs, the texture-slot and gldb callees are stubs, the heap is served. The
  adapters build on `assets_cache::with_cache`, which the cache adapter's
  state conversion and logging moved into (see Decisions).
- **The entries' asset pointers are NULL** in these specifications (in
  `cache_load.toml` the entries 4 to 19 point to a buffer). The pointers of a
  deferred-release queue are compared as raw bytes inside a new heap block
  (VERIFICATION §3), where an object of the case has the runner's address and
  the port a token; with a buffer the release of such an entry could not match.
  The queue growth is compared with the NULL assets.
- **`gldialog_entrypoint_4`** runs for each of the 560 text assets (type 3, ids
  0x1848 to 0x1C6B that hold data). The counts of entries and slots stop one
  short of the capacity (see the finding on the full cache). The block offset,
  the hold and the pin, the state words and the cache are compared.
- **`gldialog_entrypoint_5`** takes the id from the state (the ids around the
  group the entries hold, -1 and 0).
- **`gldbstring_entrypoint_1`** has three kinds of input. The real tables: the
  text assets without their first byte, which is the address the callers hold
  (the runner hands a function the start of an asset; the test supplies the cut
  assets, the way the model family's tests cut a section), language 0. The
  synthetic tables `StringBank` (three language blocks at 0x30, 0x400 and
  0x800, count bytes 0 to 12, the first ten entries of length 2 with ids
  around the string numbers -4 to 11) and `StringBankRandom` (every byte behind
  the count random, so entries have any length). The original calls
  `_gldialog_entrypoint_0` for the language: a function of the dialog overlay,
  which a specification cannot load as well as the string overlay (one overlay
  per specification), so it is a stub (R-7.4: the boundary of the overlay
  loader) that returns the language. It is 0 in the build; entries with the
  values 1 and 2 test the arithmetic on the index with the synthetic tables,
  which the game cannot reach.
- **`func_800E71B8`** calls `_gldialog_entrypoint_1` through the loader's stub;
  the dialog overlay is loaded in its specification, so the call runs for
  real. The text is a struct of its first four bytes drawn around the marker.

## Mutation check

61 mutations of the three modules, one at a time, each run against the whole
oracle test of the module (the port was rebuilt for each; the file was
restored after each). Script `scripts/mutate.py` of the worker (not kept in the
repositories).

- **56 caught by the oracle at the first run.** `func_800E71B8` and the marker
  (8): either byte, `||` for `&&`, either test dropped, a skip of 1, of 0, and a
  skip of 2 without the marker. The language-block offset (3): the head size 0
  and 2, the bytes swapped. The dialog's state and the open (11): the reset
  (id 0, asset kept, id kept), the hold and the pin dropped or counted down, the
  id and the asset not stored, the block offset plus one, the language index
  plus one. The close (7): the unpin and the unhold dropped or counted up,
  no free, no reset, the free before the unhold. The search (16): the id bias
  0x81 and 0x7F, the entry head 1 and 3, the entries one late or at the count
  byte, the count one byte late, one entry too many or too few, the length plus
  one or ignored, the id and length bytes swapped, `!=` for `==`, the text
  offset one early, the language ignored, the language plus one. The acquire
  (5) and the release (6): the hold, the pin, the unhold and the unpin dropped
  or counted the wrong way, no free, the free before the unhold, no asset
  given.
- **5 survived the first run:**
  - Three in the dialog's language-block offset (the shift by 7, the high byte
    dropped, the language multiplied by 1): equivalent for
    `dialog.toml`, where the language is 0 and the language-0 block of every
    text asset lies below offset 256. The same function is the string search's
    and the strings specification tests it with the languages 1 and 2 and
    offsets of 0x400 and 0x800: all three are caught there, and by the unit
    tests of `text::dialog`.
  - `find_string` comparing `(id + 0x80) as u8` for the int: a gap in the
    specification (no string number outside -128 to 127 reached the
    comparison). Closed: the synthetic tables get the string numbers 252, 256,
    267, -256, -244, 32763 and -32764 as special values (the numbers whose
    biased value is a byte only modulo 256); caught afterwards.
  - `find_string` reporting a length one too long: the original returns only
    the pointer, so the length of the `StringRef` is not visible to the
    oracle. Caught by the unit tests of `text::strings`.

## Findings: bt_assets::text

- **[G, latent]** `gldialog_entrypoint_4`: no NULL check on the asset the cache
  gives. With a full cache (135 entries, or 130 slots in use) it holds and pins
  the entry asked for last, then reads the bytes behind address 0 (a
  bad-address exception). The port panics ("undefined in the port"); the
  oracle's counts stop one short of the capacity, so the case is not compared.
  Fragment `deviations.md`.
- **[G, latent]** `gldbstring_entrypoint_0` with a full cache: the asset is
  NULL, the entry asked for last is held and pinned all the same, and the
  function returns 1, which the callers then search
  (`gldbstring_entrypoint_1` reads address 1). The port returns `None` after
  the same calls. Compared (the counts reach the capacity in `strings.toml`).
  `deviations.md`.
- **[G, latent]** `gldbstring_entrypoint_1` reads the language offset, the
  count and the entries without a bound. All 560 text assets of the ROM are
  searched for every string number inside their bounds
  (`crates/bt-assets/tests/text_rom.rs`). The port panics where the original
  would read on. `deviations.md`.
- **[D]** `func_800E71B8`: the parameter is a text address, not an index; the
  call of `_gldialog_entrypoint_1()` has no argument and works through `$a0`;
  `ch/jiggy/gamenew.c` names the result `alpha`. `decomp_notes.md`.
- **[D]** `D_801275E0` is declared as a struct with 0x20 bytes of padding in
  `overlays/gl/dialog.c`; its fields are `D_80127600` and the word behind it,
  which the same file also declares as `s32 D_80127600[]`. `decomp_notes.md`.
- **[D]** `gldbstring_entrypoint_0` overwrites its first parameter at once and
  returns a pointer as `s32`; `gldbstring_entrypoint_2` is declared with an
  `Actor *` and no return statement and every caller passes the asset id;
  `gldialog_entrypoint_5` ignores its parameter; `gldialog_entrypoint_1` is
  declared `int`. `decomp_notes.md`.
- **[E]** The language index is a setting of `DialogState` that starts at 0; the
  original's function returns a constant. Equivalent while nothing sets it,
  which nothing in the decompiled code does.
- **[E]** A text pointer is an asset and an offset; the string table's pointer
  one byte into the asset is the asset, and the offsets count that byte.
- **[E]** The frees of the release are returned to the caller instead of being
  made (D-20, D-23).
- **[A]** The 560 ids are a superset of the ids the callers pass: the callers
  take them from scripts and tables (the dialog scripts of the actors, the
  quiz, the credits and the menus) that cannot be listed from the C. Every
  text asset in the range that holds data is tested. The oracle cannot say
  which of them the game opens.
- **[A]** The oracle's synthetic string tables have three languages; the
  supported ROM's tables have as many as the head says, and the game reads the
  first only (the language index is 0).
- **[A]** The stub `_gldialog_entrypoint_0` stands for a function the port has
  (`DialogState::language_index`) and which is compared in `dialog.toml`; the
  strings specification therefore does not compare the call into the other
  overlay, only that it is made once per search.
- **[A]** `allow` lists the cache functions by name (`func_800D674C`,
  `func_800D70D0`, ...): the runner takes the TU of the function under test
  only, so the other TUs listed in `tu` are provenance. No static function of
  those TUs was reached.
- **[Q]** Which texts carry the alternate-text marker (0xFD 0x6A) and what the
  dialog box does with the other placeholder (0xAE instead of 0x7E). None of the
  3,469 strings that the 560 text assets give for language 0 begins with it
  (counted by `crates/bt-assets/tests/text_rom.rs`), so the marker is on texts
  built at run time or in another language, or unused in this build. Carried in
  the open questions of `overlays/gl/dialog.c`.
