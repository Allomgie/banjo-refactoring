# Notes for the decompilation

Status: **draft**. Findings of category **D** from porting
([PORTING_GUIDE §9](PORTING_GUIDE.md#9-the-findings-report)): places where the
decompiled C matches byte for byte but tells something wrong or misleading. A
name, a type or a struct view produces no bytes, and sometimes not even a
missing argument does, so matching code can still mislead.

This list is for the author of the decompilation. Nothing here is changed in
the decomp repository from this project. The entries describe; they do not
copy code ([R-1.9](RULES.md#1-legal-boundary-the-rom)).

Bugs in the game itself (category G) are not listed here; they are in
[`DEVIATIONS.md`](DEVIATIONS.md).

| TU | Where | Finding | Source |
|---|---|---|---|
| `core2/1EAAD80.c` | `func_800D1960` | Calls `func_800D16C4()` without an argument. It works only because `$a0` still holds `param_0` at that point; passing `param_0` would produce the same code, so the original source almost certainly passed it | trial translation, 2026-10-21 |
| `core2/1EAAD80.c` | `D_8011AF50`, `D_8011AF52` | One table of 21 rows {HUD counter id, capacity} is declared three ways in the same TU (`u8[]`, an array of a two-`s16` struct, and `s16[][2]` starting at the second field). One declaration would make clear that the capacities live in that table | trial translation, 2026-10-21 |
| `core2/1ED8C80.c` | local struct `LocalActor` | Names the pointer at actor+0x10 `marker`. The other views in the same TU, and ARCHITECTURE §4.3, show that +0x10 is the way to the actor's `ActorInfo`; the marker pointer is at +0x0 | trial translation, 2026-10-21 |
| `core2/1ED8C80.c` | local structs | Eight different local struct views of the actor in one TU (`ActorFF62C`, `LocalActor`, `S_FF3EC`, …), with overlapping bitfields under different names. Candidates for one shared actor type once the type catalogue exists | trial translation, 2026-10-21 |
| `include/common.h` | `Actor`, word at +0x7C | Declares a 1-bit field `unk7C_28` at bit 28, but `func_8010038C` reads bits 16–31 of the same word as one 16-bit activity radius (`LocalActor.radius` in `core2/1ED8C80.c`). One of the two declarations is wrong | type catalogue, 2026-10-30 |
| `include/common.h` | `Actor`, bits 16–17 of the word at +0x78 | Declared as two 1-bit fields `unk79_1`/`unk79_0`, but the update loop reads them as one 2-bit fade value (`ActorFF62C.local_6`) | type catalogue, 2026-10-30 |
| `include/maps.h` | `map_e` 0xC9–0xCE | All six ids are named `MT_KICKBALL_3`; 0xCB is the GGM Crushing Shed (`overlays/ch/crusherboulder.c`). The others still need checking | ARCHITECTURE §4.10, still present at fork-main 2f2f9ae |
| `include/common.h` | `Unk80132ED0` | This is the map marker (the pool of 200 markers at `D_80132ED0`, `core2/1EC4CC0.c`) and the type of `Actor`+0x0, but it carries only an address name. At the same time two unrelated local structs are called `ActorMarker` (`core2/1EA1DA0.c`, 2 bytes; `overlays/ba/shoes.c`), which invites confusing them | type catalogue, 2026-10-30 |
| `include/core2/1EB5980.h` | `func_800DC128` | Declares the return type `u8`; the definition returns `s32`, and no caller narrows the result (IDO leaves that to the callee), so every caller sees the full word. The mole's dialog (`overlays/su/mole.c`) draws message ids 0xD6F–0xD7D through it. The header type misleads | RNG port, checked against the assembly of the mole's callers, 2026-11-04 |
| `core2/1EB5980.c` | `func_800DC324` | Declared `int` but returns nothing; its only caller (`core2/1EA9160.c`) declares it `void` | RNG port, 2026-11-04 |
| `src/overlays/ba/playerstate.h` | `PlayerState` +0x188 | Typed as `bs_kazfly_s *`, but it is the scratch block shared by the states of one family (`ba/statemem`, ARCHITECTURE §4.13); Kazooie flight is one of its users | type catalogue, 2026-10-30 |
| `core2/1E8D2C0.c` | `func_800B3A40` | Typed `(OSMesgQueue *pool, struct OSIoMesgHdr *prev, ...)`; the first is the run pool and the second a free-run link `{next, size}` (the local `OSIoMesgHdr` is not libultra's header). `func_800B3BDC` takes the pool as `s32`, `func_800B42A0` as `void *`, and `func_800B4134` a pointer to the field that holds the pool pointer | bt_core::collections report (P3), 2026-11-05 |
| `core2/1E8D2C0.c` | `LocalHeap` | Declared as three halfwords (element size, capacity, free head), 6 bytes. The header is 4 bytes; `free_head` is the first halfword of element 0, the head link, whose size halfword is always 0 | bt_core::collections report (P3), 2026-11-05 |
| `core2/1E8D2C0.c` | `func_800B4290`, `func_800B4374` | `func_800B4290` is declared `s32` and has no `return`; both callers ignore the value. `func_800B4374` has no declared type (K&R `int`) and returns `pool[2]`, the head of the free list | bt_core::collections report (P3), 2026-11-05 |
| `core2/1EB3750.c` | `func_800DAA8C` | The length argument is the size of the whole buffer in 32-bit words, including the word of the count (the only caller passes 2 for 7 bits). The mapping note read it as a bug | bt_core::collections report (P3), 2026-11-05 |
| `core2/vector.c`, `core2/1EB3750.c` | `vector_new`, `func_800DAA34` | Both allocate and fill a block but have no `return` statement; their callers use the pointer left in `$v0` (checked for `func_800DAA34`: the oracle compares the returned pointer with the block) | bt_core::collections report (P3), 2026-11-05 |
| `core2/1E8D2C0.c` | `func_800B42FC` | Calls `heap_alloc` with a second argument (`count`); `heap_alloc` takes the size only, so the argument is dead | bt_core::collections report (P3b), 2026-11-05 |
| `core2/1E8D2C0.c` | `func_800B3C40`, `func_800B3CDC`, `func_800B3EDC` | `func_800B3C40` is typed to return a `BlockLink *`, but it returns the address of the `next` halfword of element `prev` (a `s16 *`), which `func_800B3CDC` carries on as its `link`. All three keep `s16 *link` pointers into the pool block (the head link at byte 4 of the block, or the `next` of a free run) and test or advance them; `BlockLink` is the free-run link `{next, size}` in disguise | bt_core::collections report (P3b), 2026-11-05 |
| `core2/1EC2FD0.c` | calls of `func_800B3CDC` and `func_800B3FD0` | The file declares `func_800B3CDC` as `extern s32 func_800B3CDC();` and passes a third argument (the pointer the handle is derived from); `func_800B3FD0` gets the same one as a fourth. The functions take two and three parameters, so the extra arguments are dead | bt_core::collections report (P3b), 2026-11-05 |
| `core2/1ECA640.c` | `func_800F1344` | Declared `void`, but the code ends with the call of `func_800F10B4` and leaves its result in the float result register; every caller declares it `f32` and uses the value | bt_core::math::scalar report (P1), 2026-11-04 |
| `core2/1ECA640.c` | `func_800F0D90`, `func_800F0E28`, `func_800F0E44` | K&R definitions without types (everything `int`). `func_800F0E28` is also declared with four arguments in `overlays/su/coaster/fly.c` and as `()` in `overlays/su/coaster/hit.c` (one call with an extra argument); `overlays/bs/trexsmall.c` passes a float expression to its `s32` parameter | bt_core::math::scalar report (P1), 2026-11-04 |
| `core1/1E2D890.c` | `func_80015ECC` | Declared `int` and has no `return`; the three callers ignore the value | bt_input::controller report (P2), 2026-11-05 |
| `core1/1E2D890.c` | `func_80015ECC`, `func_80015F5C`, `func_80016038` | The pad argument (for `func_80016038` an `s32 pad[4]`) is never read; they always answer for pad 0 as the game sees it | bt_input::controller report (P2), 2026-11-05 |
| `overlays/su/baddie/joy.c` | entry points 6, 7, 8 | Call `func_80016B30`, `func_80016B54` and `func_80016068` with the pad only; the button index (or the `out` pointer) and the result travel in the registers of the entry point, and the callees are declared `void` | bt_input::controller report (P2), 2026-11-05 |
| `core1/1E2D890.c` | `D_800799E0`, `D_800799F8`, `D_80079A04`, `D_80079A14`, `D_80079AC0`, `D_80079AF4`, `D_80079AF8`, `D_800799C0` | Several arrays are declared more than once with different element types and extents (the hold counters four ways, pad 0 as 13 words with the 14th as `D_80079AF4`, `D_800799C0` as `[256][2]` with four rows used) | bt_input::controller report (P2), 2026-11-05 |
| `core1/1E2F380.c` | rumble channel fields `unk0`, `unkC`, `unk10`, `unk14`, `unk18` | They are the pak-present flag, duration, elapsed time, start intensity and end intensity | bt_input::controller report (P2), 2026-11-05 |
| `core1/1E2D890.c` | `func_80016B9C`, `func_80016BBC` | K&R definitions whose `u16 mask` arrives as a promoted `int`; the functions use the low 16 bits | bt_input::controller report (P2), 2026-11-05 |

The trial translations were quick and not checked against the assembly; each
entry should be confirmed before it is acted on.
