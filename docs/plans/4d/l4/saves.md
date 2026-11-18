# Plan: `progress::{save_checksum, save_store, save_data, save_slots, global_settings}` (from `gl/crc.c`, `gl/gamestore.c`, `gl/gamedata.c`, `gl/savegame.c`, `gl/obaldata.c`, `gl/obalsettings.c`, and `func_801168AC` of `core2/1EF0140`; decomp FORK `banjo-tooie`)

## 1. Summary

The EEPROM saves (ARCHITECTURE §4.17): two copies of the global settings
(0x80 bytes each) and four slots of 0x1C0 bytes for the three game files
(one slot is the spare). Layers, bottom up:

- `save_checksum`: an 8-byte checksum at the end of a block (a forward and
  a backward hash over a 64-bit state; bit-exact).
- `save_store`: read (with checksum test), write (only on the 16K EEPROM
  kind), erase (8 zero bytes) of a settings copy or a slot.
- `save_data`: the slot image: a magic word and sections `{id, length,
  data}` from seven providers (version, file number, play time,
  collectibles, minigames, flags block 0; id 0 ends).
- `save_slots`: the three files' cache and the file → slot map; load,
  crash-safe save through the spare slot, copy, erase.
- `global_settings`: the settings image (version byte, the global flags'
  bytes, the minigames' global bytes), load (best of two copies), save
  when the global flags changed, and the settings themselves (widescreen,
  screen offset, sound mode) kept in global flags.

Shape: free functions over the world for everything that touches the
EEPROM or the providers; the images are plain byte arrays
(`SlotImage = [u8; 0x1C0]`, `SettingsImage = [u8; 0x80]`) because their
bytes are the format; `SaveSlots` is a plain record (R-leaf in 4b-4's
`Progress`, Q-4dL4-17); the section table becomes the enum
`SaveSection` with matches.

## 2. Contract                         (ids C1…)

| Id | Original | R/W | Calls | Stop | Raw | Wraps | Domain | Adapter | Not obs. |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_80800000_glcrc`, ep0, ep1, `func_801168AC` | the block's last 8 bytes (ep0) | none | none | – | the 64-bit state (wrapping add), shifts | any block ≥ 8 bytes | `func_801168AC` from the assembly | – |
| C2 | `glgamestore` (12) | the caller's buffer | EEPROM read/write (`_gleeprom_entrypoint_2`, `_1`), C1, `glglobaldata` ep1 | none | status 0..3 | – | slot 0..3, copy 0..1 | EEPROM kind `D_80079D70[0x7B]` (platform) | – |
| C3 | `glgamedata` (14) | the image | the providers (C7), C1 | none | section ids 0..6 | lengths `u8` | ids below 7 | – | ep0's total (computed, unused) |
| C4 | `glsavegame` (18) | `SaveSlots`; the cached images | C2, C3, heap | none | file number byte | – | file 0..2, slot 0..3 | the cache images are served-heap blocks (`Call::alloc`, I24, Q-4dL4-32) | the scratch buffers (`skip_scratch`, I25, Q-4dL4-33) |
| C5 | `glglobaldata` (6) | the settings image; the providers' bytes | C1 | none | version byte | – | – | – | ep0's total |
| C6 | `glglobalsettings` (15) | global flags 0xBB9, 0xBBA (6 bits), 0xBC0 (6), 0xBC6 (2), 0xD54 | C2, C5, `set_widescreen`, `func_80015670`, `func_80012F0C`, `func_80012F34`, flags | none | biased offsets | offset + bias clamped above only | sound mode 0..3 | the sound table is ROM content | – |
| C7 | the providers (other owners) | their state | – | – | – | – | – | stubs | – |

Exceptions:

- **O6:** the reads return `Result<(), SaveError>` with the original's
  codes (`ReadFailed` 2, `Corrupt` 3, `WriteFailed` 1); `glgamedata_entrypoint_3`
  returns `Option<(usize, usize)>` (offset, length) for its out-parameters;
  `glglobalsettings_entrypoint_5` returns `(i32, i32)`;
  `func_80800168_glglobalsettings` returns `Option<(u8, Box<SettingsImage>)>`
  for the valid copy and its image (the C swaps the caller's buffer).
- **O13:** `glcrc_entrypoint_1` returns 0 or a fixed non-zero code; its
  one caller tests non-zero: `checksum_matches -> bool`.
- **O5:** files 0..2 and slots 0..3 come from the callers' literals and
  from the map (the game select, the pause menu's replay); the file number
  of an image comes from the EEPROM (§7).

## 3. State                            (ids T…)

- T1 `SaveSlots` (`D_80127618`, 0x13 bytes) as R-leaf of 4b-4's
  `Progress` (Q-4dL4-17). `D_80127614` is not part of it (the quiz's
  pointer, wave 5).
- The erase source `B_80800270_glgamestore` (bss, never written): the
  port writes 8 zero bytes (§7).
- T2 `SaveTables { sound_modes: [SoundModeRow; 4] }` (ROM: the settings'
  sound table, I9).

## 4. Types                            (ids T…)

```rust
pub type SlotImage = [u8; 0x1C0];
pub type SettingsImage = [u8; 0x80];
/// The original's status codes (O6).
pub enum SaveError { WriteFailed = 1, ReadFailed = 2, Corrupt = 3 }
/// An EEPROM slot (0..3) and a game file (0..2).
pub struct EepromSlot(pub u8);
pub struct SaveFile(pub u8);
/// Where a block lies (`func_80800030`, `func_80800038`).
pub enum EepromBlock { Settings(u8), Slot(EepromSlot) }
/// The seven sections (O2: the provider table's rows, code).
pub enum SaveSection { End, Version, File, PlayTime, Collectibles, Minigames, FlagsBlock }
/// T1.
pub struct SaveSlots {
    pub cache: [Option<Box<SlotImage>>; 3], // +0x00 (O4: freed → null)
    pub slot_of_file: [Option<EepromSlot>; 3], // +0x0C (O4: -1)
    pub spare: Option<EepromSlot>,          // +0x0F (O4: -1)
    pub cache_enabled: bool,                // +0x10 (O1: 0/1)
    pub scanned: bool,                      // +0x11 (O1: set by the scan; read by 4b, `core2/1EAD060.c`)
    pub current_file: Option<SaveFile>,     // +0x12 (O4: -1)
}
pub struct SoundModeRow { pub output: i16, pub volume: i16 }
```

## 5. Functions                        (ids F…)

`save_checksum` (3 + 1):

| Id | Original(s) | Rust item | Kind | fixed/pref |
|---|---|---|---|---|
| F1 | `func_801168AC` (port from the assembly) | `step(state: &mut u64) -> u32` | free (pure) | fixed |
| F2 | `func_80800000_glcrc` | `checksum(bytes: &[u8]) -> [u32; 2]` | free (pure) | fixed |
| F3 | `glcrc_entrypoint_0`, `_1` | `write_checksum(block: &mut [u8])`, `checksum_matches(block: &[u8]) -> bool` | free (pure) | fixed |

`save_store` (12):

| Id | Original(s) | Rust item | Kind | fixed/pref |
|---|---|---|---|---|
| F4 | `func_80800030`, `func_80800038` | `EepromBlock::offset() -> u32` | method | fixed |
| F5 | `func_80800000_glgamestore`, `func_8080006C` | `read_block(world, block, buf: &mut [u8]) -> Result<(), SaveError>` | free | fixed |
| F6 | ep0, ep1 | `read_slot(world, slot, &mut SlotImage)`, `read_settings(world, copy, &mut SettingsImage)` (`-> Result`) | free | fixed |
| F7 | `func_8080013C`, ep2, ep3 | `write_block(world, block, &[u8]) -> Result`; `write_slot`, `write_settings` | free | fixed |
| F8 | `func_808001E0`, ep4, ep5 | `erase_block(world, block) -> Result`; `erase_slot`, `erase_settings` | free | fixed |

`save_data` (14):

| Id | Original(s) | Rust item | Kind | fixed/pref |
|---|---|---|---|---|
| F9 | `func_80800000_glgamedata`, `func_80800008`, `glsavegame_entrypoint_5`, `_6` | `SaveSection::Version`/`File` arms of F11 | merged | fixed |
| F10 | ep0 | `image_len(world) -> usize` (no caller uses it: kept for the format's tests) | free | preferred |
| F11 | (the table `D_808004F0`) | `SaveSection::len(world)`, `read(world, &[u8])`, `write(world, &mut [u8])` | free (match) | fixed |
| F12 | `func_80800084`, `func_80800098`, ep1 | `build_image(world, &mut SlotImage)` with private `write_magic`, `write_section` | free | fixed |
| F13 | `func_808001E4`, `func_808001F0`, ep2 | `apply_image(world, &SlotImage)` with private `apply_section` | free | fixed |
| F14 | `func_808002CC`, ep3, ep4, ep5 | `has_magic(&SlotImage) -> bool`, `find_section(&SlotImage, id) -> Option<(usize, usize)>`, `version_matches`, `validate(world, &SlotImage) -> ImageCheck` | free | fixed |
| F15 | ep6 | `clear_image(&mut SlotImage)` | free (pure) | fixed |

`save_slots` (18):

| Id | Original(s) | Rust item | Kind | fixed/pref |
|---|---|---|---|---|
| F16 | `func_80800000_glsavegame` | (`Box::new([0; 0x1C0])`, D-20) | merged into callers | fixed |
| F17 | `func_80800020`, `func_808000CC` | `load_slot(world, slot, &mut SlotImage) -> Result` (3 tries, checks, clears on failure), `file_of_image(&SlotImage) -> Option<SaveFile>` | free | fixed |
| F18 | ep0 | `scan_slots(world)` | free | fixed |
| F19 | `func_808002E0`, `func_8080036C` | `store_slot(world, slot, &SlotImage) -> Result`, `wipe_slot(world, slot) -> Result` (3 tries each) | free | fixed |
| F20 | ep1, ep2, ep3, ep4 | `SaveSlots::free_cache`, `file_used(file) -> bool`, `any_file_used() -> bool`, `cached(file) -> &SlotImage` | methods | fixed |
| F21 | `func_808004B8`, `func_808004C4` | `SaveSlots::current_file` written directly (O11) | merged | fixed |
| F22 | ep7, ep8, ep9, ep10 | `save_file(world, file)`, `load_file(world, file)`, `erase_file(world, file)`, `copy_file(world, dst, src)` (`-> Result`) | free | fixed |

`global_settings` (6 + 15):

| Id | Original(s) | Rust item | Kind | fixed/pref |
|---|---|---|---|---|
| F23 | `glglobaldata_entrypoint_0` | `settings_image_len(world) -> usize` (no caller uses it) | free | preferred |
| F24 | `glglobaldata_entrypoint_1`, `func_80800124` | `settings_version_matches(&SettingsImage) -> bool`; the version byte written in F25 | free | fixed |
| F25 | `glglobaldata_entrypoint_2`, `_3`, `_4` | `apply_settings_image(world, &SettingsImage)`, `build_settings_image(world, &mut SettingsImage)`, `clear_settings_image` | free | fixed |
| F26 | `glglobalsettings_entrypoint_0`, `func_80800034` | `reset_settings(world)`, `reapply_settings(world)` | free | fixed |
| F27 | `func_80800084`, `func_808000A4`, `func_80800114`, `func_80800168` | (Box), `load_settings_copy(world, copy, &mut SettingsImage) -> Result`, `erase_other_copies(world, keep: Option<u8>)`, `best_settings_copy(world) -> Option<(u8, Box<SettingsImage>)>` | free | fixed |
| F28 | ep1, `func_80800278`, ep2 | `load_settings(world)`, `store_settings_copy(world, copy, &SettingsImage) -> Result`, `save_settings_if_changed(world) -> Result` (4d F7) | free | fixed |
| F29 | ep3 to ep8 | `widescreen_enabled`, `set_widescreen`, `screen_offset -> (i32, i32)`, `set_screen_offset(x, y)`, `sound_mode -> i32`, `set_sound_mode(mode)` | free | fixed |

Environment: `SaveWorld: ProgressWorld + CollectiblesWorld + MinigameWorld + StorageWorld + AudioBackendWorld + GfxBackendWorld + ProgressState` (bundle, K3).

## 6. The cut

- Files under `progress/`: `save_checksum.rs` (F1 to F3), `save_store.rs`
  (F4 to F8), `save_data.rs` (F9 to F15), `save_slots.rs` (F16 to F22),
  `global_settings.rs` (F23 to F29). The largest function is F18 (~45
  lines): two loops, kept in one function (the second reads the first's
  `used`).
- Merges: F4 (two offsets of one layout: case "one computation, two
  constants"); F9/F11 (a function-pointer table: closed set); F16 and the
  settings allocation (D-20); F21 (setters of a pub field, O11).

## 7. Idioms

- **Register pass-through** (category D, assembly read for
  `glgamestore_entrypoint_0`, `_4`, `glgamedata_entrypoint_0`, `_2`):
  `func_80800000_glgamestore`, `func_8080013C`, `_glgamestore_entrypoint_4`'s
  `func_80800038()`, `_5`'s `func_80800030()`, `glgamedata_entrypoint_5`'s
  `func_808002CC()` are called without the arguments they use; the
  arguments stay in `a0..a2`. The port passes them.
- **K&R results:** `glgamestore_entrypoint_0`, `_2`, `_3`, `_5` return
  their helper's status (v0): the port returns it.
  `glgamedata_entrypoint_0` and `glglobaldata_entrypoint_0` return
  nothing useful (no caller reads them); `glglobalsettings_entrypoint_7`
  returns the flag counter (v0).
- **The erase writes 8 bytes from a 4-byte object**
  (`B_80800270_glgamestore`): the rest is the overlay's bss padding
  (0x10 bytes, nothing writes it): always zero. The port writes
  `[0; 8]` (no deviation).
- **A crafted image** (valid checksum, structure and version, but a file
  number outside 1..3, or no file section) makes `glsavegame_entrypoint_0`
  index the map with −1 or 3.. (beside the map, into the cache pointers
  or the spare) and later `used[-1]` on the stack. Panic "save file number
  outside the three files" in `file_of_image`'s caller; glitch candidate
  (EEPROM content), DEVIATIONS row.
- **Corrupt sections in `apply_image`**: `glgamedata_entrypoint_2` does not
  validate; a section id of 7 or more reads beside the provider table, and
  a chain without id 0 runs past the image. Callers validate first
  (`func_80800020`), except `copy_file`, which applies a cleared image on
  a failed read (id 0 at once: harmless). Panic "save section beyond the
  provider table" / "save image without end"; DEVIATIONS rows (glitch
  candidates).
- **`copy_file` applies the source to the live game** before building the
  destination: the running game's state becomes the source file's.
  Reproduced (category G: defined behaviour).
- **`save_file` does not refresh the cache** of the file (the cached image
  keeps the old content until the next scan); `erase_file` clears it.
  Reproduced (category G).
- **The written slot is read back and the result ignored**
  (`func_808002E0`, `func_80800278`): the read is kept (it is an EEPROM
  call the oracle sees).
- **The scan's spare** is the last slot that failed or held a duplicate;
  a duplicate file keeps the first slot.
- **`best_settings_copy` erases the other copy** when both are valid
  (inside a load).
- **`set_screen_offset` clamps above only** (0x3F after the bias); the
  only caller clamps the offset before (U4).
- **The checksum's step** (`func_801168AC`, 64-bit operations, hand
  assembly): new = ((s & 1) << 32 | (s >> 1) & 0xFFFF_FFFF) ^ ((s &
  0xF_FFFF) << 12); then new ^= (new >> 20) & 0xFFF; the state becomes
  new, the result is its low 32 bits. The seed is a code constant of
  `func_80800000_glcrc`; the byte is added shifted by `shift & 0xF` (7 per
  byte forward, 3 per byte backward, continuing).

## 8. Names                            (ids N…)

- N1 "slot" (an EEPROM place, 0..3), "file" (a game file, 0..2), "spare",
  "copy" (of the settings), "image" (a block's bytes), "section".
- N2 `SaveError` keeps the original's numbers.

## 9. For the specification and the adapter

What the oracle can observe (VERIFICATION §3 and §4, checked in full
2026-11-17), per layer. The gaps were Q-4dL4-27, Q-4dL4-29 and
Q-4dL4-32 (in `option_menu.md`) and Q-4dL4-30, Q-4dL4-31 and Q-4dL4-33
(§11); the runner builds them (I20, I22 to I25; P1-01, 2026-11-18), and
Q-4dL4-30 stays (b). Each layer is its own overlay, so every call from
one layer into another is a call into another overlay. Those calls run
for real (the other layers named in `overlays`, I20).

- `save_checksum`: pure. Compared are the returned words and the 8 bytes
  written into the caller's block. ep0 and ep1 take a `"u8[448]"` input
  and the size as an `i32` input, with `range` up to 0x1C0 and the
  specials 8, 0x80 and 0x1C0. `func_80800000_glcrc` takes an end pointer
  into the block, which generated cases leave NULL (§4), so it is
  covered through ep0 and ep1, plus hand-set cases
  (`object_ref(block, n)`). `func_801168AC` is resident hand assembly:
  it is in `allow` in the crc file, and has its own `[[function]]` with
  the 64-bit state as a `"u32[2]"` input. Fuzz F1 and F2 against the
  original.
- `save_store`: the EEPROM entries (`_gleeprom_entrypoint_2` read,
  `_1` write) are stubs. Their arguments are `["u32", …]` for the offset,
  then the buffer and the size. The write's buffer is a `ptr`: it is the
  caller's object, so its bytes are compared as that object. The read's
  buffer is `{ out = "u8[448]" }` in ep0's file and `{ out = "u8[128]" }`
  in ep1's. A read's bytes are drawn per case, and the status is
  `"random"`. The read helper `func_8080006C` takes the size as an
  argument, which an out-parameter cannot follow (Q-4dL4-30): it is
  covered through ep0 and ep1. The erase writes 8 bytes from the TU's
  bss object, a `ptr` to that symbol (`Call::address_of`). The EEPROM
  kind is a `[[state]]` block of `D_80079D70`, with a layout whose one
  field is the word at index 0x7B, `special = [2]`.
  `func_8080013C`'s pass-through arguments (category D) are three
  inputs, which the runner puts into `a0..a2`.
- `save_data`: compared are the image bytes after the build. The
  providers are called through the overlay's table of resident entries:
  the call reaches the stub at that symbol, logged on both sides. The
  length providers have a fixed `value` each, and each read provider an
  out-parameter of exactly that length. The apply's providers get a
  `ptr` into the image (a reference with an offset) and the length as
  `i32`, which suffices: the image is an object of the case. The
  section of the file number (`_glsavegame_entrypoint_5`, `_6`) is U5's
  own `save_slots`, another overlay (Q-4dL4-27).
- `save_slots`: the record `D_80127618` is a `[[state]]` block of T1's
  layout. Its three cache pointers are `ptr` fields that `points_to` a
  0x1C0-byte image, each `nullable = true` (I22, Q-4dL4-29). `[heap]`
  serves `heap_alloc` and `heap_free`:
  - the cache images that `scan_slots` allocates outlive the call. They
    are compared as allocations, and the record's pointers to them as
    references; the candidate reports them with `Call::alloc` and stores
    the reference in the `ptr` state words (I24, Q-4dL4-32 (ii));
  - the reads into a freshly allocated buffer write there on both sides
    (I24, Q-4dL4-32 (i));
  - the scratch buffers (the scan's, the read-back buffer of
    `store_slot`, those of save, copy and erase) are invisible in the
    port (D-20) and left out of the log with `skip_scratch = true` (I25,
    Q-4dL4-33);
  - the three tries of load, store and wipe get the EEPROM status per
    call (`values` or `per_call`, I23, Q-4dL4-31), so a second or third
    try that succeeds is reached, and two slots with different files in
    `scan_slots`.
- `global_settings`: compared are the global flags (stubs of the flag
  owner), the EEPROM calls, and the audio and gfx backend calls with
  their arguments. The 0x80-byte buffers are served-heap blocks (I24,
  I25). The two copies' reads are drawn per call (I23, Q-4dL4-31), so
  one valid and one invalid copy is reached, and `best_settings_copy`'s
  buffer swap is observable: which block holds the result and which is
  freed depends on how many copies were valid. The port returns that
  number with the result, so the adapter can name the blocks.

Bands: the screen offset bias and the clamp at 0x3F.

## 10. Considered and rejected

- Typed images (a struct per section): the bytes are the EEPROM format and
  the providers write them; a struct would need a second encoding.
- Caching through `Vec<u8>`: fixed sizes; arrays.
- Returning the original's `int` statuses: `Result` with the codes.

## 11. Open questions                  (ids Q…)

- **Q-4dL4-17 (demand on 4b-4).** `Progress` gets `save_slots: SaveSlots`
  (L4's record; `D_80127618` is a core variable). Recommended: so.
  **Answered (2026-11-18, P4-07):** applied to 4b-4's plan by its part: `Progress::save_slots`.
- **Q-4dL4-18 (demand on `bt_platform::storage`, not yet ported).** L4
  needs `StorageWorld::eeprom_read(offset, &mut [u8]) -> bool` (failed),
  `eeprom_write(offset, &[u8]) -> bool` and `eeprom_kind() -> u8`
  (`D_80079D70[0x7B]`). Recommended: so (the owner's names win).
  **Answered (2026-11-18, P4-03):** listed in the lower-crate follow-up (`bt_platform::storage`'s EEPROM read and write); the porter takes the crate's names when porting.
- **Q-4dL4-19 (demand on the collectibles and minigame owners).**
  Providers: `collectibles_save_len/read/write` (`func_800D1C70`,
  `_1C78`, `_1DFC`), `minigames_save_len/read/write` (`func_800D2140`,
  `_2148`, `_2188`), `minigames_global_bytes() -> &mut [u8]`
  (`func_800D21B0`). 4b-4's play time and flags block exist (F34 to F36,
  F22 to F25). Recommended: so.
  **Answered (2026-11-18, P4-15):** wave 5's plans take the save providers as written (R-up).
- **Q-4dL4-20 (core map).** `func_801168AC` lies in the hand assembly
  `core2/1EF0140` (unidentified in the core map); it belongs to
  `progress::save_checksum`. Recommended: the map names it.
  **Answered (2026-11-18, P4-18):** the core map names the hand-assembly function (`progress::save_checksum`); a work item of the mapping section (record `APPLY_C.md` §5).
- **Q-4dL4-30 (an out-parameter whose length is an argument).** The read
  helper `func_8080006C_glgamestore(offset, buf, size)` passes its size
  to the EEPROM read. A pointee or out-parameter whose length depends on
  another argument is not built (§3, I16). Options:
  - (a) runner: `len_arg = <n>` on a pointee or out-parameter;
  - (b) cover the helper only through its two callers, ep0 (0x1C0) and
    ep1 (0x80), whose sizes are fixed.

  Recommended (b), which reaches every path of the helper; (a) only if a
  later TU needs it.
  **Answered (2026-11-18, P1-01):** (b): the helper is covered through its two callers.
- **Q-4dL4-31 (stub values per call).** A stub returns the same value,
  and writes the same out-values, in every call of a case (§3: "values
  that change from call to call" are not built). U5's paths that need
  two calls to differ cannot be reached:
  - the second or third try that succeeds (`load_slot`, `store_slot`,
    `wipe_slot`, `load_settings_copy`);
  - one settings copy valid and the other not (`best_settings_copy`);
  - two slots with different files in `scan_slots`, and with them the
    duplicate and the spare.

  Options:
  - (a) runner: a value list per stub (`values = [...]`, call by call,
    the last one repeating), or values drawn per call, the same on both
    sides;
  - (b) unit tests over a scripted storage for these paths.

  Recommended (a).
  **Answered (2026-11-18, P1-01):** (a): `values` and `per_call` (I23); §9 reaches these paths.
- **Q-4dL4-33 (scratch buffers under `[heap]`).** The original allocates
  and frees scratch buffers inside one call: the scan's buffer, the
  read-back buffer of `store_slot`, the buffers of save, copy and erase,
  and the settings' buffers. I11 compares every allocation, with its
  final bytes, and every free, in order. The port's scratch buffers are
  locals (D-20), so the adapter cannot report them. Options:
  - (a) runner: a `[heap]` option that leaves out blocks allocated and
    freed in the same call, while blocks that outlive the call are still
    compared;
  - (b) O12 observer hooks on `StorageWorld` (`scratch_taken(len)`,
    `scratch_released(&[u8])`, empty defaults), called where the
    original allocates and frees;
  - (c) the adapter rebuilds the scratch log from the port's results,
    which duplicates the logic.

  Recommended (a): the allocator is dropped by D-20, and a scratch
  buffer is no state. The crate has no hooks.
  **Answered (2026-11-18, P1-01):** (a): `skip_scratch = true` in `[heap]` (I25); no hooks.

## 12. Checks

- [x] C read in full; 68 functions once each in §5, plus `func_801168AC`.
- [x] Assembly: the K&R returns and pass-throughs; `func_801168AC`.
- [x] Closed sets: `SaveSection`, `EepromBlock`; O4 for the map, spare,
      cache and current file; O6 results.
- [x] No `&mut` output except the image buffers the format fills.
- [x] Grep: 4b-4 `GameFlags` (`global_bytes`, block 0), `PlayTime`;
      `bt_rom::verify::eeprom_tamper_value` (not this); `bt_render`'s
      `aspect::set` (`set_widescreen`); `bt_platform::storage` (empty).
- [x] For each save function what the oracle observes (§9).
- [x] No values of initialised data (the sound table is ROM).
- Not checked: the callers' use of the status codes beyond zero/non-zero
  (the game select is wave 5); kept as codes.
