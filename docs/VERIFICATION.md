# Verification

Status: **draft**. This document describes how the port shows that it behaves
like the original ([R-0.3](RULES.md#0-principle-equivalent-not-identical)). The
rules are in [`RULES.md` §7](RULES.md#7-verification). The decision behind it is
[D-12](ARCHITECTURE.md#decision-log): the decompiled C is the blueprint, and the
IDO-built original functions are the oracle.

Parts marked *(proposed)* have been suggested but not yet confirmed by the
author. Open questions use the IDs B-1 to B-10 of
[`ARCHITECTURE.md` §6](ARCHITECTURE.md#6-open-questions).

Nothing in this document, and nothing the tooling described here produces, is
taken from the ROM or the decompilation's build output
([R-1.1](RULES.md#1-legal-boundary-the-rom), [R-1.7](RULES.md#1-legal-boundary-the-rom),
[R-1.9](RULES.md#1-legal-boundary-the-rom)).

## Contents

1. [Purpose and the meaning of "verified"](#1-purpose-and-the-meaning-of-verified)
2. [The three levels: blueprint, oracle, candidate](#2-the-three-levels-blueprint-oracle-candidate)
3. [The MIPS runner](#3-the-mips-runner)
4. [Harness specifications](#4-harness-specifications)
5. [Verification kinds per TU](#5-verification-kinds-per-tu)
6. [Equivalence boundaries](#6-equivalence-boundaries)
7. [Traces](#7-traces)
8. [Tooling and the fuzz engine](#8-tooling-and-the-fuzz-engine)
9. [Open questions](#9-open-questions)

---

## 1. Purpose and the meaning of "verified"

The port is equivalent to the original, not identical to it
([R-0.2](RULES.md#0-principle-equivalent-not-identical)). Equivalence is a claim
about behaviour, so it has to be shown by running both sides on the same inputs
and comparing what they do.

A module is `verified` when such tests exist and pass
([R-7.1](RULES.md#7-verification)). Code that compiles and looks right is
`ported`. The status lives in the mapping
([R-6.3](RULES.md#6-provenance-and-documentation)).

"Behaves like the original" means: behaves like the code that is in the ROM.
That is the point of this whole set-up. A test against anything else, for
example the C code compiled for the PC, only shows that the port behaves like
*that* build.

## 2. The three levels: blueprint, oracle, candidate

| Level | What runs | What it is for |
|---|---|---|
| Blueprint | the decompiled C code (read, not executed) | input ranges, edge cases, the state a function reads and writes, sensible input generators |
| Oracle | **the IDO-compiled functions** of the matching build, executed in a **MIPS runner** | the reference behaviour, as in the ROM |
| Candidate | the Rust function | is compared against the oracle |

**Why the C code is not simply compiled for the PC.** The matching project
builds the C code with IDO, the original compiler, so the functions come out
exactly as in the ROM. A host build with GCC or Clang would test "C on x86-64",
not the N64's behaviour:

- **Endianness:** type punning, unions and byte access to a `u32` give other
  values on a little-endian machine.
- **Pointers:** 64-bit pointers shift struct layouts, and offset arithmetic on
  raw pointers breaks.
- **Floats:** K&R-style functions promote `float` to `double`. Rounding and
  conversions differ.
- **Undefined behaviour** that IDO happened to translate "right" may be
  translated differently by another compiler.

The compiler is therefore not changed: the oracle is IDO's output, run on an
emulated CPU ([R-7.2](RULES.md#7-verification)).

**The blueprint** decides what is worth testing. Every harness takes its input
ranges, edge cases and state from the C code
([R-7.3](RULES.md#7-verification)). The C code is read, never executed as the
reference.

**Optional fourth level:** a host-native build of the later, readable C fork
can serve as a fast pre-screen for simple, pure functions. It is never the
oracle.

## 3. The MIPS runner

Built in phase 0 (B-1 and [D-16](ARCHITECTURE.md#decision-log), 2026-11-04).
The runner uses Unicorn 2.1.5 (QEMU's MIPS32 core, big-endian) and corrects
what Unicorn gets wrong against the VR4300. It lives in its own repository,
`mips-runner`, next to this one:
- crate `runner`: loading the build, running a function, the harness;
- crate `port_tests`: the adapters of the ported modules, the oracle tests
  and the fuzz target.

`port_tests` depends on the port crates by path. This repository keeps the
harness specifications (§4); its own tests need no build and no ROM.
Unicorn is GPL-2.0, which is one reason the runner stays outside.

**Inputs.** The ELF and the linker map of the matching build, which the
developer builds locally from their own ROM (`build/us/` of the decomp). Its
directory comes from `BT_BUILD_DIR` or from a gitignored local file. Nothing
of it enters any repository ([R-1.7](RULES.md#1-legal-boundary-the-rom)).
Without it, the oracle tests are skipped and pass.

**Image.** Every allocated section inside the 4 MB of RDRAM is loaded at its
link address, except the boot code, whose place the buffers take after boot.
Symbols come from the ELF, and the TU of each function from the `.text`
lines of the map. A specification with `segment = "boot"` (§4) runs against
the boot image instead (`Image::load_boot`): the boot segment (`.boot`,
`.boot_bss`) in place of the sections it overlaps, as RDRAM is while the game
boots. The boot copies of core1's code run there (first used by
`compression_boot.toml`, the boot copy of the inflate).

**Overlays** (infrastructure step I4). All overlays are linked to one
window at `0x80800000`; the game copies one to the heap and relocates it.
The runner instead loads the overlay a specification names (`overlay`, §4)
at its link address, where its code needs no relocation: its section and
its bss, without the header the linker places after the previous overlay.
The image then sees the resident symbols and only that overlay's, so equal
names in two overlays cannot be confused, and the map assigns the
overlay's functions to its TU. 128 KB of the window are mapped (the largest
overlay of the build ends below 64 KB); without an overlay, the window is
unmapped, as beyond RDRAM. One difference stays: past the overlay's own
data the console has the rest of the heap, the runner zeroes up to the end
of the window and unmapped memory after it. Input ranges therefore keep
reads inside the overlay. Pointers to the
overlay's data are its link addresses on the original side; where a
function returns or stores one, the specification compares it as a
reference, like any pointer (§6).

**Memory and addresses.** RDRAM is mapped at physical 0 and reached through
KSEG0 and KSEG1. The CPU runs in kernel mode with Status.ERL and EXL clear,
so KUSEG goes through the TLB. The TLB is empty, as the game's code expects
no mapping there, so a NULL pointer raises a TLB exception as on the
console and the call ends as `BadAddress`. A separate runner region outside
RDRAM holds the stack and the return sentinel, and a second one, the asset
area (4 MB at `0x80400000`, I9), the ROM assets and output buffers a test
passes by pointer. RDRAM, the overlay window (when an overlay is loaded), the
space of further overlays (when there are any, I20) and the runner regions
are the only memory mapped; the reset tracks all of them by pages.

**CPU state.** All registers zero, FCSR as libultra sets it for every thread
(FS | EV).

**Calling convention.** o32: words in `$a0`–`$a3`, then the stack above the
16-byte home space; doubles aligned to 8; `$f12`/`$f14` only while every
earlier argument is floating point. K&R functions receive promoted
doubles; the specification says which. `$ra` points to a sentinel, and the
run stops when the block there is about to run. Results are read from
`$v0`, `$v1`, `$f0` and `$f1`.

**State.** Globals are written and read through their symbols. Arrays of
plain values (`f32[3]`, `i16[3]` and the like) are passed by pointer: the
runner places them in a test arena in the runner region, outside the game's
RDRAM, passes their addresses, and reads them back after the call. Both
sides' arrays are compared, whether the function reads or writes them, and
also when the call traps, so what was stored before a trap counts too.
Structs are passed the same way (infrastructure step I2). The
specification describes their layout as far as the test needs it: the
fields the function touches, with types and ranges; all other bytes are
random. A pointer field is NULL, or refers to another object of the case,
built from its own layout; with `nullable` it is NULL in about a quarter of
the cases and refers to its object otherwise, each field on its own
(infrastructure step I22, below). Pointers inside structs, and pointers a function
returns, are compared as what they refer to ("object k at offset o"),
never as addresses (§6). After the call the whole byte image of every
object is compared. A global that is an array of structs, such as the
state of the four controller pads, is a block state word (infrastructure
step I10): an object of `count` structs of a layout, placed at the
global's own address instead of the test arena, and compared the same way.

**The served heap** (infrastructure step I11). The game's allocator
(`heap_alloc`, `heap_realloc`, `heap_free` in core1) needs the heap that
the game sets up at boot, which a test does not have, and the port replaces
it by Rust allocation anyway. A specification that names these functions
in `[heap]` has the runner serve them itself from a region of its own
(1 MB mapped at 0x80900000; a call is served 256 KB unless `[heap] size`
asks for more, up to the whole region; running out ends the call as a bad
address):
- an allocation returns a fresh block, zeroed (in the game it holds
  whatever was there, so a function that reads it before writing it is a
  finding);
- a reallocation always moves the block and copies the old contents;
- a free only records the block.

What the heap did is compared like a result, in order: every allocation
with the block's bytes at the end of the call, every free as a
reference. A new block is an object after the case's objects, so pointers
to it are normalised like any other. The adapter reports the Rust side's
allocations and frees through the call (`Call::alloc`, `Call::free`), in
the same order: a reallocation is the allocation of the new block, then
the free of the old one. Pointer fields inside a new block are compared as
raw bytes unless the block has a layout (I24, below); blocks allocated and
freed within the call can be left out (I25).

**Display lists** (infrastructure step I6). The render code writes GBI
commands through a cursor: a `Gfx **` argument, or a `Gfx *` in a struct,
that it moves on by one command (two words) at a time; some functions
allocate matrices from a second cursor the same way. A specification
declares such an argument or field a cursor (§4), whatever its C type. The
runner gives each cursor a zeroed buffer in the test arena, between two
guards of 64 zero bytes, and for a cursor argument a cell of four bytes
that points to the buffer's start; the function receives the cell's
address. Callees run for real under `allow` and write into the same list.
After the call:
- the cursor (the cell, or the struct's field) is compared like every
  pointer, as a reference into its buffer;
- the **display list** is the commands from the buffer's start to the
  cursor, with the addresses in them normalised (§6). A cursor that ends
  before the buffer, past it or between two commands is not an error of the
  runner: it is part of what is compared, and no candidate can match it;
- a byte cursor's buffer (matrices) is compared as bytes;
- a write into a guard is reported like the overrun of a buffer (I9).

All runner regions (the test arena, the asset area, the served heap) lie
below 16 MB, so the physical address of everything a case holds has a zero
top byte, as every address of the console has; the top byte of a
display-list address is its segment.

**Entry points** (infrastructure step I13). Hand-written assembly has
entry points that are labels inside another function, with symbols of
size 0 (`func_800136E4`, mlNormalizeAngle, inside `func_800136D0`). A
specification names them like functions: the run starts at the label,
and the allowed code is that of the function holding it.

**Overlay entries** (infrastructure step I14). Resident code calls an
overlay through loader stubs (`_mlspline_entrypoint_N`): the stub asks the
game's loader to load and relocate the overlay, and then jumps to the
function (`mlspline_entrypoint_N`). The runner has the overlay at its link
address already, so in an image with an overlay loaded, a call of a stub of
that overlay goes on in the overlay's function, with the caller's registers
and return address. The overlay's function must be allowed; the stub itself
need not be. The loader is not compared.

**Further overlays** (infrastructure step I20). A function that calls into
a second overlay (the player's timeout entry calls the timer overlay's
countdown through `_batimer_decrement`; the anti-tamper entries of `gldbDll`
call `gleeprom` and `glreflight`) needs that overlay too, and the window
holds only one. A specification names the further overlays in `overlays`
(§4), besides its own in `overlay`, which stays at its link address, so
nothing changes for a specification without the key. The runner loads each
further overlay at an address of its own and relocates it there, as the
game's loader relocates an overlay into its heap:
- the overlays go one after another from `RELOCATED_BASE` (0x80A00000),
  each on a 64 KB boundary (the largest overlay of the build, with its
  bss, takes 0xB5E0 bytes), in a space of 5 MB below the runner region;
  only the part in use is mapped, and the window stays unmapped when the
  specification has no overlay of its own;
- the ELF keeps the relocations of every overlay (`.rel.<overlay>`). The
  runner applies those that refer to the overlay's own sections: a data
  word (`R_MIPS_32`) and a jump (`R_MIPS_26`) move by the distance, the
  upper half of an address (`R_MIPS_HI16`) by the distance's upper half;
  the lower half (`R_MIPS_LO16`) stays, since the distance is a multiple of
  64 KB. Relocations to resident symbols or to absolute symbols outside the
  window stay as linked. Any other relocation type, and a relocation to a
  symbol of another overlay, refuse to load (the build has neither: its
  overlays use only these four types and refer only to themselves and to
  resident code);
- the further overlay's symbols, functions and TU (its `.text` lines of
  the map, moved by the same distance) are where it now is, and its loader
  stubs lead there (I14), so a call through a stub runs the callee for
  real when `allow` names it. `"<overlay>:*"` in `allow` allows all code of
  a loaded overlay, its `static` functions included;
- a symbol can be qualified by its overlay, `"batimer:batimer_decrement"`,
  everywhere a specification names one (stubs, `allow`, globals). A name
  that two loaded overlays define is ambiguous without it. The build has
  no such name today (overlay symbols carry their overlay's name), so the
  qualified form is the rule's safeguard rather than a daily need.

Pointers into a further overlay are its new addresses on the original side,
and a specification compares them the way it compares pointers into the
primary overlay (§6), never as numbers. A stub of an
overlay that is not loaded stays what it was: a call of it leaves the
allowed code. A function pointer that the specification writes as a link
address of the window (`spline.toml`) points into nothing once the overlay
is relocated; such inputs become names of functions (I21). Tested by
`runner/tests/i20_further_overlays.rs`: `bstimeout_entrypoint_5` with
`batimer` relocated runs `batimer_decrement` and the resident clamp for
real and matches a Rust candidate on every case, a candidate without the
clamp is caught, and a sweep runs every function of the port's overlay
specifications (369 functions of 39 overlays, their special cases) at the
link address and relocated with equal observations. The sweep groups the
specifications by their own overlay and their further ones and relocates
the further overlays too, one after another behind the relocated own one,
so a function that calls into a further overlay is compared as well.

**Function addresses as case data** (infrastructure step I21). A word that
holds the address of a function of the build (a menu's handler, the loader
stub of an option's entry, the evaluator a spline integrator calls) cannot
be drawn at random: the original would jump anywhere. A callback field
(I19) does not fit where the port dispatches through an enum: it turns the
callee into a logged stub. A field or an input of type `fn` holds one of
the functions its `one_of` names (symbols, overlay-qualified where needed,
I20), drawn per case:
- the case and the candidate hold a token per symbol: the file's `fn`
  symbols are numbered in the order of their first appearance (the layouts'
  fields, then the functions' inputs; `SpecFile::fn_symbols`), and
  `harness::fn_ref(file, name)` gives the word, `harness::fn_name(file,
  word)` the name back. The adapter maps the word to the port's value (a
  handler variant) and back;
- the original gets the symbol's address (`Image::symbol`, in the image the
  specification runs against, so a relocated overlay's function is found
  where it is). After the call, an address of one of the file's `fn`
  symbols becomes its token again wherever pointers are normalised: in
  pointer and `fn` fields, in a pointer result, and in the frees of the
  served heap's log. So both sides compare the function by name, never by address; a
  function outside the file's set stays its address, which no candidate
  can match;
- a call through the word reaches the function, which runs for real under
  `allow` or is a stub, logged under its name; the candidate makes the
  port's call (`Call::stub(name, ...)` for a stub);
- an input's functions are its special values, so the special cases take
  each of them once; random cases draw one. A field draws one per case, or
  NULL in about a quarter of the cases with `nullable`;
- the fuzz codec gives a choice one byte (and a nullable field one byte
  more for NULL).

A stub's arguments are logged as before: a `ptr` or `u32` argument that
holds a function's address is its address, and the adapter passes
`Call::address_of(name, 0)`. `harness::describe_with` names a `fn` field
with its set. Tested by `runner/tests/i21_fn_words.rs`: an own instruction
sequence that calls through a nullable `fn` field, copies it and stores a
`fn` input, against a candidate that matches and three that are caught
(wrong function stored, no NULL test, the raw address returned), and the
twenty spline integrator entries of `spline.toml` with their evaluator as a
`fn` input, equal to the link-address form at the link address and with
`mlspline` relocated (240 cases).

**Nullable pointer fields** (infrastructure step I22). A `ptr` field with
`points_to` and `nullable = true` is NULL in about a quarter of the cases
and refers to its object otherwise, each field on its own, for code that
tests the pointers one by one (a menu's title and boxes, the cache
pointers of the save code). The byte that decides is drawn only for a
nullable field, so the cases of every other layout stay as they were; a
NULL field has no object behind it. The fuzz codec gives the field one
byte for NULL, before the object. Tested by
`runner/tests/i22_nullable_pointers.rs` (two nullable fields, all four
patterns, a candidate without one NULL test caught).

**Stub values per call** (infrastructure step I23). A stub returns the
same value in every call of a case unless the specification says
otherwise, in one of three ways. `values = [...]` fixes the return value
of each call: the first call returns the first, and so on, and past the
end the last repeats (a load that succeeds on the third try:
`values = [-1, -1, 0]`). `per_call = n` draws what the stub draws in a
case (a `"random"` or `"random_bool"` value, the drawn values of its
out-parameters, the high word of a 64-bit value) once for each of its
first `n` calls; past them the last call repeats. With `step = [low,
high]` as well, the stub is a counter, such as the CPU's cycle count: the
first call returns the drawn `value`, each later one the previous value
plus a step drawn from the range, and past the drawn steps the last step
again, so a spin on it always ends (`low` is at least 1). Both sides get
the same value in the same call: the machine counts the calls of each
stub from the start of the run, `Call::stub_out` (and `Call::stub`,
`Call::stub_with`) counts those of the candidate; `StubExtra::call` gives
what call `k` returns, for a case built by hand. The later calls are
drawn after everything else of the case, and only for such a stub, so
the cases of every other specification stay as they were. Not for
ROM-DMA stubs, callbacks with `then` or stubs that hand out objects
(I17, I18). Tested by `runner/tests/i23_stub_values.rs` (a retry with
an out-parameter: fixed and drawn per call, each path reached, a
candidate that tries once caught; a spin on a counter past its drawn
readings; a candidate that counts from 0 caught).

**Blocks of the served heap on the candidate side** (infrastructure step
I24). The reference `Call::alloc` returns is a pointer like any other, as
the original's block is an object after the case's: the adapter passes it
to a stub (`StubArg::ptr`, `StubArg::out`), stores it in a pointer field
of an object or of another block, or in a `ptr` state word. A `ptr` state
word holds a reference on both sides (NULL in the drawn cases; the runner
writes the address before the call and reads it back as a reference). A
stub's out-parameter that points into a block of the call writes its
values there on the candidate side too, as the original's stub writes into
its block; `Call::block_mut` gives the adapter the block's bytes to fill
after allocating it. `[heap] layouts` names the layouts of the blocks the
function allocates: a new block of a layout's size is that struct, and its
pointer fields (`ptr` and `fn`) are compared as references, like those of
an object; without a layout they stay raw bytes, which no candidate can
match. A layout is found by the block's size, so no two of the list have
one size. The report names the first record that differs and, in a block
with a layout, the field. Tested by `runner/tests/i24_heap_blocks.rs` (a
stub writes into a new block, the block in a stub's log, in a state word
and in its own pointer field; three candidates caught, the field, the log
and the state word named; without the layout no candidate matches).

**Scratch blocks of the served heap** (infrastructure step I25). With
`skip_scratch = true` in `[heap]`, the blocks the function allocates and
frees within the call are left out of the heap's log: scratch buffers,
which the port keeps as locals. A pointer into such a block, in a stub's
log or anywhere else, is `harness::STACK`, like a local of the frame, so
the adapter passes `StubArg::out(STACK)` for its local buffer. The blocks
that outlive the call are compared as before and numbered among
themselves (the first is object `objects.len()`); the adapter reports only
those (`Call::alloc` for a scratch block is a difference). A free of a
block the case holds stays in the log. Tested by
`runner/tests/i25_scratch_blocks.rs` (a scratch buffer a stub fills, then
a block that is kept: the port's local matches with the option and is
caught without it, an adapter that reports the scratch block is caught
with it).

**An asset behind a struct field** (infrastructure step I26). A `ptr`
field with `points_to_asset = "<input>"` points, in every case, to the
asset that the function's asset input (I9) holds in that case, for code
that reaches ROM content through a record (a menu that reads its string
table through a field). The input must hold bytes (not `form = "id"`),
and every function whose struct inputs or state blocks reach the layout
must have it. The field is set after the case is built and draws nothing,
so other cases stay as they were; the original gets the asset's address
in the asset area, and the field is compared as a reference to the asset.
The adapter finds the asset through the field (`ref_object`). Tested by
`runner/tests/i26_asset_fields.rs` (eight made-up assets in four
mutants each, a function that reads a byte of the table through the field
and compares the field with its asset argument; a candidate that reads
the next byte caught).

**ROM reads by bus address** (infrastructure step I27). A ROM-DMA stub
whose callee takes the cartridge's bus address (KSEG1, 0xB0000000 and up)
rather than a ROM offset gets `base` in its `dma` table, which the runner
subtracts from the offset argument before the copy; the log holds the
argument as passed, and a read outside the ROM still ends the call as a
bad address (at the address passed). The adapter subtracts the same base
when it reads `Call::cartridge`. Tested by
`runner/tests/i27_rom_bus_base.rs` (a word read by bus address from a
made-up cartridge; without `base` the read leaves the ROM).

**Bad fetches on one machine** (infrastructure step I28). A call that
jumps to unmapped memory in KSEG0 or KSEG1 (a function pointer or a return
address outside the mapped regions) ends as `BadAddress` with `Fetch` at
that address, after the jump's delay slot, as before, and every later call
on the same machine runs as on a fresh one. Unicorn fails such a fetch
inside its translator and leaves the translator broken: the next block it
translated crashed the host process (SIGSEGV), which lost every result of
the test binary. So the runner ends the call before the fetch: the
instruction hook sees a taken branch or jump to an unmapped page and stops
the run after the delay slot (an event of the slot itself still ends the
call first), and a jump of the runner's own hooks (a stub's return, a
loader stub, a continuation) to such an address ends the call there. A
fetch from KUSEG or KSEG2 fails earlier, in the empty TLB, and was never
affected. Tested by `runner/tests/i28_fetch_crash.rs` (`mlspline` with the
function pointers of `spline.toml` moved to unmapped addresses, the first
12 seed cases of every function on one machine: 144 bad fetches at the
moved addresses, every other case returns; without the guard the process
died at the first new block after the first bad fetch).

**64-bit operations** (infrastructure step I29, decided 2026-12-10 for
l4/saves). The VR4300 has 64-bit registers, Unicorn 32-bit ones. A register
holds a *wide* value when its 64 bits are not the sign extension of its
lower word; the runner keeps the upper word of such a register aside and
carries out in its code hook what wide values and the doubleword
instructions need. Without a wide value and a doubleword instruction, every
instruction runs in Unicorn as before. Carried out, as on the console:
`ld` and `sd`; the doubleword shifts `dsll`, `dsrl`, `dsra`, `dsll32`,
`dsrl32`, `dsra32` and `dsllv`, `dsrlv`, `dsrav` (by the low six bits of
the register); `daddiu` and `daddu` (modulo 2^64, no trap); and, while a
source is wide, the logical operations `and`, `or`, `xor`, `nor`, `andi`,
`ori`, `xori` on all 64 bits (the immediates zero-extended). A 32-bit
instruction writes the sign extension of its 32-bit result, which ends the
upper word. An instruction that Unicorn would run on a wide source ends the
call as `Exception::WideOperand` at that instruction, never with a guessed
value, where the console's result is unpredictable (32-bit arithmetic with
overflow trap, multiplication, division, `srl`, `sra`, the variable 32-bit
shifts) or depends on the upper word (comparisons, branches, jumps, the
address of a load or store, a move to a coprocessor). Only the lower word
counts, as on the console, for `sll` and the stored register of `sb`, `sh`,
`swl`, `sw`, `swr`; `addu`, `addiu` and `subu` compute the sign extension of
the 32-bit result of the lower words, as before I29 (MIPS III leaves them
unpredictable on a wide source; kept so that no earlier result changes, an
open question for the author). A branch or jump whose delay slot the runner
carries out, or whose slot reads a wide source, runs together with its slot
in the branch's hook, as for `ld` and `sd`; a wide source in the slot ends
the call at the branch, before the slot runs. The other 64-bit instructions
(`ddiv`, `ddivu`, `dmult`, `dmultu`, `dadd`, `daddi`, `dsub`, `dsubu`, the
unaligned doubleword loads and stores) end the call as a reserved
instruction, or as a wide operand on a wide source. The functions of the
build with doubleword operations besides `ld` and `sd`: the hand-written
`func_80116850`, `func_80116898` and `func_801168AC` (the save checksum
step) of `core2/1EF0140`, and libultra's `long long` helpers of `ll.c` in
core1 and their boot copies. All of them run, except the helpers of 64-bit
division and multiplication (`__ll_div`, `__ll_mod`, `__ll_rem`, `__ll_mul`,
`__ull_div`, `__ull_rem`, `__ull_divremi`). Tested by
`runner/tests/i29_doubleword_ops.rs`: each carried-out instruction on
hand-chosen and seeded doublewords (both words, sign bits, shift amounts 0,
1, 31, 32, 63) against the MIPS III semantics written out in the test;
doubleword and logical operations in delay slots; nine 32-bit instructions
that end the call on a wide source and run on its sign-extended twin, and a
store in a slot that ends the call without storing; `func_801168AC` in
chains of four steps from 45 seeded and hand-chosen states,
`func_80116850`, `func_80116898` and the three 64-bit shifts of libultra
(both copies) against references computed in the test from the semantics;
the division and multiplication helpers end the call visibly; the LCG step
of the RNG runs as before, also right after the checksum step on the same
machine.

**Callees** ([R-7.4](RULES.md#7-verification),
[B-3](ARCHITECTURE.md#6-open-questions)). The specification fixes which code
may run: the function itself, its whole TU, or a list. Every executed block
must lie in an allowed function; anything else ends the call with the
callee's name. The whole TU is its `.text` input sections in the linker map,
so its `static` functions, which have no symbol in the ELF, may run too
(found with `bt_input::mapping`, 2026-11-08). Stubs follow R-7.4: callees run for real by default, and a
stub replaces a call only for hardware and OS, or where the call crosses an
interface of the architecture. The specification names each stub and its
return values; the log of the stub calls is compared like a result. In the
runner, the entry of a stubbed function logs the call, sets the result
registers and returns to the caller (infrastructure step I3).

**Stub arguments** (infrastructure step I15). The log of a stub call holds
every argument the specification declares, read at the stub's entry from
the place the o32 convention gives it (`StubSpec::places`). The argument
area is a sequence of words in the order of the arguments: the first four
words are the registers `$a0` to `$a3`, word `n` from the fifth on lies at
`4n($sp)` in the caller's frame (the first 16 bytes there are the home
space of the register arguments). A 64-bit argument takes two words, the
high one first, and starts at an even word, so a word may stay unused
before it. Each of the first two arguments is in a float register instead
(`$f12`, `$f14`; a double with `$f13`, `$f15` as its high word) if it is a
float and no argument before it is an integer or a pointer; every other
float is a word like an integer, in a register or on the stack. This is how
IDO compiles the call of a prototyped function; a callee without a
prototype gets its floats as doubles, which the specification then declares
as `f64`. The runner does not know variadic callees.

An argument can also be declared by what it points to (a **pointee**): an
array or a struct of a layout. The runner then reads the memory behind the
pointer at the stub's entry, since a struct the callee reads often lies in
the caller's frame and is gone, or overwritten by the next call, when the
function returns. The log holds where the pointee lies and its values: one
per array element or per element of each field of the layout, in the
layout's order. Bytes of a struct that no field covers are not logged
(padding, and members the caller does not set, hold what the stack held
before). Pointers among the values are normalised like every pointer (§6);
they are not followed. A pointer that cannot be read (NULL) has no values.

A pointer into the stack has no object, and where in which frame it points
is the compiler's choice. In the log of a stub call every such pointer is
one fixed token (`harness::STACK`): a `ptr` argument, the place of a
pointee, a pointer inside a pointee. So the log says *that* the callee was
given something the caller holds in its frame, and what it contained, and
nothing about the frame. The Rust side passes such a thing by value or as a
borrow of a local; the adapter logs it as `StubArg::local`. Its contents
alone would not tell a temporary from a pointer to an object of the case
(a callee may keep the pointer, or write through it), and the token alone
would not compare what the callee reads; so both are logged.
`harness::describe_with` names the first stub call that differs, each of its
arguments that differ by index and type, a pointee's value by its field or
element, and both values. First used by the sound player (the ten arguments
of the voice start and the voice config, `bt_audio::engine::sndplayer`).

**Out-parameters and wide results** (infrastructure step I16). A callee
that fills something for its caller (a vector, a viewport, a found flag)
is a stub whose pointer argument is declared as an out-parameter. A case
holds the values for it, drawn like the elements of an input (range,
special values, the B-10 values of a float with bounds) or fixed by the
specification, the same in every call of the stub in the case. At the
stub's entry, after the call is logged, the runner writes them through the
pointer, wherever it points: into an object of the case, into the caller's
frame, into the build's data. Of a struct only the fields of its layout
are written. The write is tracked like a store of the function. The Rust
side receives the same values from `Call::stub_out` and goes on with them,
so a function whose control flow depends on what the callee wrote is
compared on every path the values open.

The log holds where the pointer points, as for a pointee, and no values
(what was there before the call is not the callee's to read). With
`inout` the contents before the write are logged as well. A pointer the
port would not pass (a local where the original passes the caller's
object) is therefore a mismatch in the log. A pointer that cannot be
written, NULL or outside the mapped memory, is not an error of the runner:
nothing is written, the call goes on, and the log shows the pointer; the
adapter has to hand over the same.

A stub can return a 64-bit value: an integer in `$v0` (high word) and
`$v1`, a double in `$f0` and `$f1`. A stub's entry may also be a label
that is no function of its own (a second entry of a hand-written routine).
Values that change from call to call of one stub in a case (a callee
that is asked in a loop until it says stop) are I23, and a write into a
block of the served heap on the Rust side is I24 (both above). Not built:
a pointee or an out-parameter whose length depends on another argument.

**Pointers as stub outputs** (infrastructure step I17). A callee that
hands its caller a pointer the caller then reads or writes through (the
view of a screen slot, a sound's definition) is a stub whose output is a
pointer to an object of the case: its return value, or a pointer it
stores through an out-parameter (a `T **` argument). The specification
names the object's type, a layout or an array (§4). The harness builds
the object with the case, like a struct input, and after everything else
of the case, so the cases of specifications without such a stub stay as
they were. The object is then an object like every other:
- the original gets it in the test arena, and the stub returns its
  address or writes it through the out-parameter's pointer;
- what the function reads through the pointer are the case's values, and
  what it writes is compared after the call with the object's whole byte
  image; pointers to it, wherever the function leaves them, are
  normalised to its reference (§6);
- the candidate receives the object's index (`StubResult::object`,
  `StubOut::object`), builds the value the port takes in place of the
  pointer from `call.objects[k]`, and writes what the port changed back
  into it.

A stub's output is the same in every call of the stub in a case, as its
values are (I16): two calls return the same address. Two outputs share
one object if they carry the same `name`: two stubs, or a return value
and an out-parameter. The name was chosen over an index by argument
because the objects of a case exist before the call and are numbered the
same on both sides, while an argument is only known when the stub is
called; the argument is in the log either way, so a port that asks for
the wrong slot is a mismatch there. The price: two calls of one stub
with different arguments get the same object. A function that needs two
different ones from one callee (a loop over all slots) takes an object
per argument value (I18, below). Not covered: a pointer into the middle
of an object, and an object in the served heap.

With `nullable` the output is NULL in about a quarter of the cases: the
callee finds nothing, the candidate gets `None`, and a NULL test the
port lacks (or has too many of) is a mismatch. `harness::describe` names
an object a stub hands out by the stub and its first call, and
`describe_with` the field of the layout (or the element of the array) that
holds the first differing byte, with both values, for every object of a
layout. The fuzz codec has no bytes for these objects: there the
pointers are NULL. First used by `runner/tests/i17_stub_objects.rs`.

**An object per argument value** (infrastructure step I18). A getter
called in a loop (the view of slot 0, 1, 2; element i of a vector) has to
hand each index its own object, the same one again when the index
repeats, and the original and the candidate must agree on which object
belongs to which index. The specification names the integer argument
that chooses the object and the number of objects, `per_arg` and `count`
in the output's `object` table (§4): the values 0 to `count - 1` have one
object each. The harness builds them with the case, after every other
object of the case (so the draws of a specification without such an
output stay as they were), each like the one object of an I17 output and,
with `nullable`, each NULL on its own (a slot without a view), and a
table of them: a word per value, a reference to the value's object or
NULL. The table is an object of the case that neither function sees; the
output refers to it.
- The original's stub reads the choosing argument at its entry (in the
  bits of its type) and returns, or stores through the out-parameter, the
  address of that value's object.
- The candidate's call of the stub (`Call::stub_out`) does the same with
  the argument the adapter passes, so `StubResult::object` and
  `StubOut::object` give the index of that value's object in
  `call.objects`. `Call::stub_object(callee, i)` and
  `Call::stub_out_object(callee, out, i)` give it without a call, for an
  adapter that builds the port's value (a slice of views, a vector's
  elements) before the function runs; the calls are still logged through
  `stub_out`, with the values the original passes.
- Outputs with the same `name` share all their objects, value by value:
  two calls with the same value, of one stub or of two, see each other's
  writes on both sides.

A value outside 0 to `count - 1` in a call of the original is a finding
of the specification, not of the port, and not an object: the run of the
case fails with an error that names the stub call, the argument and the
value, and the specification raises `count` or narrows the inputs that
lead to the value. NULL was rejected because the original would then
take a path the game never takes and the port would have to copy it, a
trap of the case for the same reason. A value of the candidate outside
the range gets NULL; the log, which shows the value, is the mismatch.

**Objects by first use** (I18, `keyed = true`). Where the values are no
small indices (an asset id the function reads from a string: the print
queue asks the asset cache for the icon of every inline sprite, each with
its own id), the output with `keyed` hands out its `count` objects in the
order in which the values first come: the first value passed gets object
0, the next different value object 1, a value passed again its object
again. Both sides count for themselves, the original's stub in the run and
`Call::stub_out` in the candidate, so they agree on every value as long as
their logs agree, and logs that differ are the mismatch already.
`Call::stub_object(callee, i)` gives the object of the `i`-th different
value. More different values than `count` in a call of the original is a
finding of the specification, as above. A keyed output has no `name`: its
order of first use is its own. The mismatch report names the object by
the value and its place (`for argument 0 = 0x1f4 (the 1st different value
passed)`). First used by `runner/tests/i18_objects_per_value.rs` (the
`marks` sequence, which asks for the ids 500, 9 and 500).

The objects of one output are separate objects of the case. They lie in
the test arena in the order of the values, but a NULL value, an object a
pointer field adds and the alignment leave gaps, so neither side may rely
on their being adjacent: an array of objects that the original indexes
itself is ordinary data of the case (a struct input or a field of one,
I2, or a block of `count` structs in a global, I10), not this feature. `harness::describe` names such an
object by its stub and value, for example `object 1 (View, returned by
func_800A8984 for argument 0 = 2, first in stub call 2)`. The fuzz codec
has no tables: there every value is NULL. Values that start elsewhere
than 0 (an index from -1, an asset id) are not covered. First used by
`runner/tests/i18_objects_per_value.rs`.

**Calls through function pointers** (infrastructure step I19). Where the
original calls through a pointer that the case holds (an actor kind's
update in its descriptor, a marker's draw callback), the callee is no
symbol a stub can replace, and the pointer is data of the case. The
specification declares such a callee as a callback stub
(`callback = true`, with a name of its own such as `"info.update"`) and
the field that holds the pointer as `type = "callback"` with `callee`
naming it. Each callback of a file gets an address of its own in a small
area behind the sentinel (`CALLBACK_BASE`, 8 bytes apart, in the order in
which the file's stubs first name them); the harness writes that address
into the field, and the runner hooks it like any stub address.
- The original's call through the pointer reaches the hook, which logs the
  call under the callback's name with its arguments (I15 captures apply)
  and returns the stub's value, as any stub does: a stub at the address,
  logged on both sides.
- The candidate's adapter reads the word of the field
  (`harness::callback_name(file, word)` gives the callback's name, or
  `None` for NULL) and logs the call as the port makes it,
  `Call::stub_with(name, args)`. A port that calls the wrong hook, calls
  in another order or leaves a call out logs a different sequence, and
  the report names the callbacks (`stub calls: 4 vs 4, first difference at
  call 1: table.step1 vs table.step2 (original vs candidate)`); a field
  that holds one is named `step1, a pointer to callback table.step1`.
- With `nullable = true` on the field the pointer is NULL in about a
  quarter of the cases, for code that tests it: a NULL test the port lacks
  is a call too many in its log. Where the original calls without a test,
  the field is not nullable, and the port's `None` is a panic it does not
  reach.
- A callback can go on in a real function of the build, as a kind's update
  calls back into the framework (deletes itself, spawns): `then = {
  function = "…", args = [...] }` jumps, after the log, to that function
  with the callback's own return address, so the function's result is the
  callback's. Its arguments are the callback's word arguments (`"argN"`)
  or the addresses of globals (`{ global = "…" }`, a scratch out-slot).
  The function runs under the usual rules: what it writes is compared as
  state or objects, and the stubs and `allow` of the function under test
  apply to it. The candidate does what the function does after logging
  the callback (the port's own up-call into the framework). A callback
  with `then` returns nothing itself, and takes no value or object.

The callback addresses are fixed per file, so `harness::callback_ref`
gives an adapter or a hand-built case the word to store. The fuzz codec
gives a nullable callback field one byte (NULL or not); the address is not
fuzzed. A callback can hand out an object (I17) like any stub: the getter
of an actor kind returns the kind's descriptor, whose own callback fields
point at further callbacks. Not covered: an out-parameter of a callback,
and a callback field inside a pointee. First used by `runner/tests/i19_callbacks.rs` (a dispatcher over
a table of five hooks, one of them tested for NULL, one going on in
`func_80101074`); the call-order test of the actor update loop
(`bt_game_core::actors::framework`) runs the kinds' callbacks this way.

**ROM stubs** (infrastructure step I9). A read of the cartridge cannot run:
the PI bus and its DMA are hardware. A ROM stub replaces such a read and
does what the DMA would have done: it copies the requested range of the
developer's ROM into guest memory, then returns 0. Which argument register
holds the destination, the ROM offset and the size (or a fixed size, as the
0x1800 bytes of `func_8001311C`) is part of the stub
(`Machine::set_rom_stubs`). The call is logged like any stub call, so the
order and the ranges of the reads are compared too. A range outside the ROM
or a destination outside the mapped memory ends the call as a bad address.
First used by the oracle of `bt_rom::compression` (the streaming decoder
reads through `func_8001311C`, core2's loader through `func_80013224` and
`func_80013324`).

**The developer's ROM** (I9, [R-1.6](RULES.md#1-legal-boundary-the-rom)).
Tests that take ROM content as input read the ROM at test time and never
store or print it: the path comes from `BT_ROM` or from `rom` in
`runner.local.toml`, which git ignores. Code the game inflates out of the
ROM is inflated by the test from that file too, never taken from a build
product of the decomp. The runner
checks the SHA-1 of the file before anything reads it and refuses any other
ROM (R-1.4); the hash is computed by the runner's own SHA-1 (FIPS 180-4,
tested with the standard's examples), not a dependency. Without a ROM such a
test is skipped with a message. The gate scripts set both paths and
`BT_REQUIRE_ROM=1`, under which a test whose specification needs the ROM
fails instead of skipping, so a gate never shows it green (decision D4 of
I9). A failing case names asset ids, offsets, lengths and hashes, never bytes
(`harness::describe`, decision D5).

**Outcomes.** Every way a call ends is a value that is compared:
- `Returned`, with the result registers;
- `Exception`, with its kind and the exact address. A `break` carries its
  code; IDO uses 7 for division by zero.
- `BadAddress`, with the address and the kind of access;
- `LeftAllowedCode`, with the callee;
- `BudgetExceeded`, when the instruction budget runs out.

**Coverage.** The block hook counts edges between blocks (AFL model, 64 KB)
for a fuzz engine (§8).

**Unicorn's limits, and how they are handled** (each found in a test):
- It reports neither the address of the instruction that raised an
  exception nor the address of a failed access. The runner saves the pages
  that differ from the pristine image before each call and, only after an
  exception, replays the call with a hook on every instruction.
- A hook on memory writes lost stores in the delay slot of `jr ra`, like
  the virtual TLB mode. So the runner does not hook memory writes. The
  instruction hook, which runs before every instruction (delay slots
  included) to judge the FPU and divisions, also decodes the address of
  every store and marks its page; a reset restores only the marked pages
  (infrastructure steps I5 and I12). At first the runner compared all
  memory with the pristine image after every call instead, which took
  four fifths of a test's time. Once per function, after its last case,
  the harness still compares all memory, and a changed page that was not
  marked is an error.
- Its virtual TLB mode lost the store in the delay slot of `jr ra` on
  every second call. The runner uses the CPU's own MMU instead (see
  "Memory and addresses").
- Its memory snapshots went stale after a second call. Memory is copied
  instead.
- It runs the MIPS32 instruction set, and the VR4300 is a MIPS III CPU.
  The game is 32-bit code, but a few hand-written units use 64-bit
  instructions. `ld` and `sd` (load and store doubleword) are carried out
  in the code hook: the hand-written inflate core (core1 `1E33E20`, its
  boot copy) and `core2/1E5B6F0` clear stack space with `sd $zero`, and
  `aligned8_memcpy` (`core1/memory_asm.s`) moves eight bytes at a time with
  `ld` and `sd`. Under o32 every register the game's 32-bit code writes
  holds the sign extension of its 32-bit value. Unicorn keeps 32-bit
  registers, so `ld` puts the lower word into the register and the runner
  keeps the upper word aside until an instruction writes the register; `sd`
  stores that upper word while it still belongs to the register's value,
  and the sign extension otherwise. An address not aligned to 8 raises the
  console's address error, and an address outside RDRAM is a bad address.
  A branch or jump whose delay slot holds `ld` or `sd` (the loop of
  `aligned8_memcpy`) is carried out together with its slot in the branch's
  hook: QEMU would raise the reserved-instruction exception in the slot
  with the branch pending in its hidden state. An exception in the slot is
  reported at the branch, as the console's EPC does. Tested by
  `runner/tests/store_doubleword.rs` (the inflate core, `aligned8_memcpy`,
  and own instruction sequences for the edges). The other 64-bit
  instructions are decided (2026-12-10, for l4/saves, whose save checksum
  step `func_801168AC` in `core2/1EF0140` shifts and combines 64-bit
  values; I29 above): the runner also carries out the doubleword shifts
  (`dsll`, `dsrl`, `dsra`, their `32` and variable forms), `daddiu`,
  `daddu`, and the logical operations on 64-bit values. An instruction
  whose console result is unpredictable on a register that holds a 64-bit
  value, or depends on its upper word, ends the call as
  `Exception::WideOperand`. The remaining 64-bit instructions (64-bit
  division and multiplication, used by libultra's `long long` helpers) end
  a call with a reserved-instruction exception, visibly.
- It differs from the VR4300 in the FPU and in division by zero (table
  below). The runner's `vr4300` module judges each instruction before it
  runs and reproduces the console.
- Exceptions are not delivered to a guest exception vector. A call ends at
  the exception, which is enough, because libultra stops the game there.
- A call that ends inside a branch delay slot (a `div.s` trap in the delay
  slot of `jr ra`) leaves QEMU's branch pending: the next call jumped to
  the old branch target first and returned 0.0, also after a reset. The
  runner keeps a clean CPU context from its start and restores it after
  every call that did not return to the sentinel (regression test
  `delay_slot_trap`, found by the B-10 count of `bt_core::math::angle`).
- A fetch from unmapped memory fails inside its translator and leaves the
  translator's delay-slot flag of the abandoned block set; the next block
  it translated read that flag before setting it and crashed the host
  (SIGSEGV). Found by the overlay sweep of I20; fixed by I28: the runner
  ends such a call before the fetch.

**libultra and hardware.** Functions that touch hardware directly (RSP,
RDP, caches, COP0 beyond the above) are not candidates for the runner;
their verification kind is `manual` (§5).

**Hardware behaviour (B-7, answered 2026-11-04).** Measured in the runner
and compared with two references that agree with each other: the
n64-systemtest test ROM, whose expected values were checked on the console,
and ares' VR4300 interpreter. Under libultra's FCSR (FS | EV: flush
subnormal results, trap on invalid operations):

| Case | Console | Unicorn alone | Runner | Rust side |
|---|---|---|---|---|
| Float-to-int conversion (`trunc`, `cvt`, `round`, `floor`, `ceil` to `.w`) of a value ≥ 2^31 or < −2^31, of infinity, NaN or a subnormal | *Unimplemented operation*, which cannot be masked: the game stops | traps as an invalid operation, but returns 0 for subnormals and does not trap when FCSR is cleared, as in IDO's `unsigned` cast | as the console | `truncate_to_i32` panics |
| Arithmetic with a subnormal operand, or with a NaN whose top mantissa bit is clear (the VR4300's own NaN, quiet in the MIPS encoding) | Unimplemented operation: stops | computes | as the console | cannot occur in a running game (see below) |
| Invalid operation (0 · ∞, ∞ − ∞, 0 / 0, √−1, a NaN with the top mantissa bit set (signaling in the MIPS encoding), an ordered compare with NaN) | trap (EV): stops | the same | the same | Rust yields NaN or `false`; equivalent only where the trap is unreachable |
| Subnormal result | flushed to ±0 (round to nearest), U and I flags set | flushed the same way, also at the rounding limit; the flags are not set | as Unicorn (the flags are still missing) | **not flushed** by x86 or ARM by default: B-10 |
| Float overflow, float division by zero | ±∞ with flags, no trap | the same | the same | the same |
| Integer division by zero, `INT_MIN / -1` | the C code is guarded by IDO's `break 7` and `break 6`, so the game stops; unguarded: LO = −1 (1 for a negative dividend), HI = dividend | other LO and HI values | as the console | Rust's `/` panics, like the guarded case |

Consequences:

- **No NaN and no subnormal arise from arithmetic in a running game.** Every
  invalid operation traps, and every subnormal result is flushed. Both can
  only come from memory: ROM data, uninitialised memory, or a reinterpreted
  bit pattern. Harness specifications therefore keep NaN, infinities and
  subnormals out of their input ranges unless a module can receive them,
  and they compare the traps where the ranges reach them.
- **Survey of the build** (`dd255b2`):
  - conversions: 1,391 `trunc.w.s`, 446 `cvt.w.s` (IDO's `unsigned` cast
    sequence), 6 `round.w.s`, 2 `trunc.w.d`;
  - divisions: 238 `div` and 6 `divu`. All divisions of the C code carry
    IDO's checks, except about a dozen in the audio library in core1,
    which are checked when it is ported.
- **B-10** (flushing on the host) is decided per module, with exceptions
  where they make sense (ARCHITECTURE §6). Not modelled yet: a subnormal
  result while FS is clear, which is an unimplemented operation on the
  console (only possible inside IDO's `unsigned` cast sequence, whose
  subtraction cannot produce one).

The rules live in the runner's `vr4300` module; its tests and the probe
`probe_b7` record the measurements.

## 4. Harness specifications

The test definitions are the real work, and they should outlive the fuzz
engine ([R-7.5](RULES.md#7-verification)). Each function group of one module
part gets one specification file, `verification/specs/<crate>/<module path>.toml`.
The first one, and the reference for the format, is
[`verification/specs/bt_core/math/rng.toml`](../verification/specs/bt_core/math/rng.toml):

```toml
module = "bt_core::math::rng"
tu = "core2/1EB5980.c"
verification = "snapshot"
callees = "tu"            # tu | function: which code runs for real (R-7.4)
cases = 500               # random cases per function, after the special values

[[state]]                 # an original global and the Rust field it becomes
name = "primary.seed"
global = "D_8012C7F0"
type = "u32"
special = [0, 1, 0xFFFFFFFF]

[[rom]]                   # initialised data, read from the build by symbol
name = "ONE_BITS"
global = "D_8011B9A0"
type = "u32"

[[function]]
original = "func_800DC128"
rust = "Rng::next_int_in"
returns = "i32"
inputs = [
  { name = "lo", type = "i32", range = "any", special = [0, 1, -1, 2147483647] },
  { name = "hi", type = "i32", range = "any", special = [0, 1, -1, 2147483647] },
]
traps = "float_to_int"
notes = "..."
```

- `overlay` names the overlay of a TU in `src/overlays`, by its section in
  the ELF, which is also the suffix of its `func_` names: `overlay =
  "glhittableDll"` for `overlays/gl/hittableDll.c`. The runner loads it at
  its link address (§3). `segment = "boot"` loads the boot segment instead,
  for a TU of `src/boot` (§3, Image).
- `overlays` names further overlays the functions call into through loader
  stubs (I20, §3); each is relocated to a place of its own, and its
  functions run for real where `allow` names them, by name, qualified
  (`"batimer:batimer_decrement"`), or all of an overlay's code
  (`"batimer:*"`). Not with `segment = "boot"`; an overlay is named once:

  ```toml
  tu = "overlays/bs/timeout.c"
  overlay = "bstimeout"
  overlays = ["batimer"]

  [[function]]
  original = "bstimeout_entrypoint_5"
  allow = ["batimer_decrement", "func_800F0E00"]
  ```
- A **`fn` field or input** (I21, §3) holds one of the functions its
  `one_of` names, drawn per case and compared by name; a field may be
  `nullable`. A **`ptr` field** with `points_to` may be `nullable` too
  (I22): NULL in about a quarter of the cases.

  ```toml
  [[layout]]
  name = "OptionMenu"
  size = 0x250
  fields = [
    { offset = 0x20, type = "ptr", name = "title", points_to = "Zoombox", nullable = true },
    { offset = 0x244, type = "fn", name = "handler", nullable = true,
      one_of = ["_gcnewoption_entrypoint_15", "_gcnewoption_entrypoint_16"] },
  ]

  [[function]]
  original = "gcnewoption_entrypoint_4"
  inputs = [
    { name = "menu", type = "OptionMenu*" },
    { name = "handler", type = "fn", one_of = ["_gcnewoption_entrypoint_15", "_gcnewpause_entrypoint_4"] },
  ]
  ```

  In the adapter, `harness::fn_name(file, word)` gives the symbol of a word
  (`None` for NULL) and `harness::fn_ref(file, name)` the word to store.
- `state` lists every global the functions read or write. Every case sets
  all of them (random or special values) and compares all of them
  afterwards, so an unintended write is caught too. A word is a scalar
  (`type`, read and written with the size of its type, with an optional
  `range` for its random values), or a block of structs that starts at the
  global (I10). A global may also be an absolute symbol of the linker
  script:

  ```toml
  [[state]]
  name = "holds"
  global = "D_800799E0"
  layout = "HoldFrames"   # a [[layout]] of the file
  count = 4               # structs in the block, default 1
  ```

  A block is generated from its layout like a struct input and compared as
  a byte image. In the adapter its slot in the state words holds a
  reference to its object (`harness::state_block`). The fuzz codec builds
  blocks the same way (§8).
- `rom` names ROM content by its symbol, never by its value (R-1.1). The
  harness reads it from the developer's build.
- `inputs` describe what the generators produce. Ranges are `"any"` or
  float bounds `[lo, hi]`; ranges and special values come from the
  blueprint. The cases are every combination of the special values (an
  array takes one special value in all its elements), then `cases` random
  ones from a fixed seed. A specification may raise `cases` above the
  default of 500 when a comment says why, for example many array inputs or
  branches that random inputs rarely reach (author, 2026-11-06).
- **B-10 by default:** every float input with bounds also gets special
  values just above the smallest normal float, positive and negative. A
  function whose divergence there is known and accepted (the standing
  B-10 rule of the porting guide, §6.1) switches them off with
  `b10 = "<reason>"`; the reason goes to the findings report.
- `[heap]` names the allocator functions the runner serves (I11, §3):

  ```toml
  [heap]
  alloc = "heap_alloc"
  realloc = "heap_realloc"
  free = "heap_free"
  ```

  `layouts` names the layouts of new blocks, found by size, whose pointer
  fields are compared as references (I24, §3; no two of one size);
  `skip_scratch = true` leaves out the blocks allocated and freed within
  the call (I25, §3; needs `free` or `realloc`). A `ptr` state word holds
  a reference, such as that of a new block:

  ```toml
  [heap]
  alloc = "heap_alloc"
  free = "heap_free"
  layouts = ["PauseRecord"]
  skip_scratch = true

  [[state]]
  name = "cache_image"
  global = "D_80127618"
  type = "ptr"
  ```

  ```rust
  let record = call.alloc(vec![0; RECORD_SIZE]);   // object objects.len() + n
  call.block_mut(record)[0x20..0x24].copy_from_slice(&title.to_be_bytes());
  call.stub_out("func_…", &[slot.into(), StubArg::out(STACK)]);  // a local buffer
  call.state[0] = Value::Ptr(record);
  ```
- `allow` lists functions outside the TU that run for real on both sides
  (R-7.4), for example `allow = ["sqrtf"]`.
- `stubs` replaces callees (R-7.4):
  `{ callee = "func_…", args = ["u32", "ptr"], returns = "i32", value = "random" }`.
  The arguments named in `args` are logged, pointers as references, and
  the log (callee, arguments, order) is compared. `value` is a number,
  `"random"` for a value drawn per case and the same on both sides, or
  `"random_bool"` for 0 or 1 drawn per case (a callee that answers yes or
  no, such as a flag of the game); without it the stub returns 0. The Rust
  side calls the stub through the adapter (`Call::stub` with the arguments
  as words, `Call::stub_with` with typed arguments).

  `args` lists the callee's arguments from the first on, as many as it has
  (I15, §3): the runner finds each in its register or on the stack from the
  types before it, so an argument in the middle cannot be left out. The
  types are the scalars of the inputs and `ptr`, the 64-bit `u64`, `i64`
  and `f64`, and, written like an input that is passed by pointer, a
  pointee: `"f32[3]"` (bytes are `"u8[16]"`) or `"<Layout>*"` for a struct
  of a `[[layout]]` of the file. A pointee is logged as where it lies and
  the values of the array's elements or of the layout's fields; give the
  layout the fields the caller sets, and no others:

  ```toml
  [[layout]]                # the config the caller builds in its frame
  name = "VoiceConfig"
  size = 6
  fields = [
    { offset = 0x0, type = "i16", name = "priority" },
    { offset = 0x2, type = "i16", name = "fx_bus" },
    { offset = 0x4, type = "u8", name = "unity_pitch" },
  ]

  [[function]]
  # ...
  stubs = [
    { callee = "func_800268D0", args = ["ptr", "VoiceConfig*"], returns = "i32", value = 1 },
    { callee = "func_80026CB0", args = ["ptr", "ptr", "f32", "i16", "u8", "u8", "u8", "f32", "u8", "i32"] },
  ]
  ```

  The adapter hands over the same arguments in the same order:

  ```rust
  call.stub_with("func_800268D0", &[
      StubArg::ptr(voice),                     // a reference, as before
      StubArg::local([                         // a pointee in the caller's frame
          Value::I16(config.priority),
          Value::I16(config.fx_bus),
          Value::U8(config.unity_pitch),
      ]),
  ]);
  ```

  A scalar is `x.into()` from the port's own type (`u8`, `i16`, `f32`, ...,
  `u64`, `f64`), a pointer `StubArg::ptr(reference)`, a pointee
  `StubArg::local(values)` if the original builds it in its frame,
  `StubArg::pointee(reference, values)` if it lies in an object of the
  case, `StubArg::null()` behind a NULL pointer. A `ptr` argument or a
  pointer field that points into the original's stack is `harness::STACK`.
  A layout used for a pointee has data and `ptr` fields only; a
  `points_to` in it is not followed.

  An argument the callee writes through is a table in place of the type
  (I16, §3): `{ out = "<pointee>" }`, where the pointee is an array, a
  scalar (one element) or `"<Layout>*"`. The values are drawn per case
  from `range` and `special` like an input's, or fixed with `value` (one
  number for all elements, or a list); a struct takes them from the
  `range` and `special` of its layout's fields and leaves every other byte
  alone. `inout` in place of `out` also logs the pointee before the write.
  `returns` may be `u64`, `i64` or `f64`; `value` is then a number or
  `"random"` (any 64 bits).

  ```toml
  stubs = [
    # fills the viewport: x, y, width, height
    { callee = "func_800A8A04", args = [
      "i32",
      { out = "i32" },
      { out = "i32" },
      { out = "i32", range = [0.0, 640.0], special = [320] },
      { out = "i32", range = [0.0, 480.0], special = [240] },
    ] },
    { callee = "func_800E3980", args = [{ out = "f32[3]", range = [-1000.0, 1000.0] }] },
    { callee = "osGetTime", returns = "u64", value = "random" },
  ]
  ```

  The adapter calls `Call::stub_out`, which returns the stub's value and
  the values of the out-parameters, and passes each out-parameter as the
  place the original's pointer has:

  ```rust
  let got = call.stub_out("func_800A8A04", &[
      view.into(),
      StubArg::out(STACK), StubArg::out(STACK),   // locals of the original
      StubArg::out(STACK), StubArg::out(STACK),
  ]);
  let (width, height) = (got.out(2).value(0).as_i32(), got.out(3).value(0).as_i32());

  // The caller's vector, an object of the case: the values are written
  // into the object as well.
  let got = call.stub_out("func_800E3980", &[StubArg::out(object_ref(dest, 0))]);
  let position = got.out(0).f32s();
  let ticks = call.stub_out("osGetTime", &[]).wide();
  ```

  `StubArg::out(call.address_of("D_…", offset))` names an out-parameter
  or, with `StubArg::pointee`, a pointee in the build's own data. A test
  that builds its cases by hand fills `Case::stub_extras` with
  `harness::stub_extras(file, function, seed)`; without it a stub writes
  nothing and `StubResult::out` panics.

  A stub hands out a pointer to an object of the case with `object`
  (I17, §3): next to `returns = "ptr"` for the pointer it returns, or in
  the table of an out-parameter `{ out = "ptr", ... }` for a pointer it
  stores there. `object` is the object's type, written like a pointee
  (`"<Layout>*"`, or an array such as `"f32[3]"` or `"u8[16]"`), or a
  table with the type and
  - `name`: outputs of the function with the same name give the same
    object (they must have the same type); without a name an output has
    an object of its own, the same in every call of its stub;
  - `nullable = true`: NULL in about a quarter of the cases;
  - for an array `range` and `special`, or `value`, as for an
    out-parameter. A struct is built from its layout like a struct
    input: its fields from their `range` and `special`, a `points_to`
    field with an object of its own, every other byte random.

  ```toml
  stubs = [
    # the view of a slot, and its viewport, which may be missing
    { callee = "func_800A8984", args = ["i32"], returns = "ptr", object = "View*" },
    { callee = "func_800A89A0", args = ["i32"], returns = "ptr",
      object = { type = "Viewport*", nullable = true } },
    # two callees that hand out the same thing, one through an out-parameter
    { callee = "func_…", args = ["i32"], returns = "ptr", object = { type = "Sound*", name = "sound" } },
    { callee = "func_…", args = ["i32", { out = "ptr", object = { type = "Sound*", name = "sound" } }] },
  ]
  ```

  The adapter gets the object's index from the stub's result, reads the
  port's value from the object and writes back what the port changed:

  ```rust
  let Some(view) = call.stub_out("func_800A8984", &[slot.into()]).object() else {
      return Ok(None);                                   // NULL: the port's `None`
  };
  let aspect = call.objects[view].f32_at(0xE8);          // read through the pointer
  call.objects[view].set_f32(0x164, zoom);               // what the port wrote

  let got = call.stub_out("func_…", &[id.into(), StubArg::out(STACK)]);
  let sound = got.out(0).object();                       // the pointer stored through argument 1
  ```

  An array is read with `Object::values` and written with
  `Object::set_values`. Two results that name the same object have the
  same index. In a case built by hand, `harness::stub_outputs(file,
  function, seed, &mut objects)` gives the stubs' values and extras with
  the objects appended; or the test places an object itself and sets the
  stub's value to `Value::Ptr(object_ref(k, 0))`.

  An object per value of an argument (I18, §3) takes `per_arg`, the
  argument that chooses (counted from 0 in `args`, an integer of one
  word), and `count`, the number of objects (at most 256): the values 0
  to `count - 1` have one object each. With `nullable` each value is NULL
  on its own. Outputs that share a `name` need the same type and `count`.

  ```toml
  stubs = [
    # the view of each of the five slots, in a loop; a slot may have none
    { callee = "func_800A8984", args = ["i32"], returns = "ptr",
      object = { type = "View*", per_arg = 0, count = 5, nullable = true } },
  ]
  ```

  The adapter calls the stub with the slot as before and gets that slot's
  object; or it builds the port's values first and logs the calls as the
  port makes them:

  ```rust
  let view = call.stub_out("func_800A8984", &[slot.into()]).object();   // the object of `slot`
  let views: Vec<Option<usize>> =
      (0..5).map(|slot| call.stub_object("func_800A8984", slot)).collect();
  ```

  `Call::stub_out_object(callee, out, i)` is the same for a pointer stored
  through out-parameter `out`. A value the original passes outside 0 to
  `count - 1` fails the test with the stub call and the value: raise
  `count`, or narrow the inputs that lead to it.

  With `keyed = true` the objects go to the values in the order of their
  first use, for any value (§3): the `i`-th different value passed gets
  object `i`. Without a `name`:

  ```toml
  stubs = [
    # the sprite of every inline icon, asked for by its asset id
    { callee = "func_800D674C", args = ["i32"], returns = "ptr",
      object = { type = "Sprite*", per_arg = 0, count = 8, keyed = true } },
  ]
  ```

  A pointer to a function the case holds (I19, §3) is a field of
  `type = "callback"` whose `callee` names a stub of the file with
  `callback = true`; `nullable = true` makes the pointer NULL in about a
  quarter of the cases. Such a stub takes `args`, `returns`, `value` and
  captures like any stub, but no `serve`; `then` (only on a callback, with
  at most four arguments, each `"argN"` for a word argument in a register
  or `{ global = "…" }`) continues in a real function after the log:

  ```toml
  [[layout]]
  name = "ActorInfo"
  size = 0x50
  fields = [
    { offset = 0xC, type = "callback", name = "update", callee = "info.update", nullable = true },
    { offset = 0x40, type = "callback", name = "on_message", callee = "info.on_message" },
  ]

  [[function]]
  original = "func_800FF62C"
  stubs = [
    { callee = "info.update", callback = true, args = ["ptr"] },
    # the kind deletes its own actor: func_800FFAB0 runs with its argument
    { callee = "info.on_message", callback = true, args = ["ptr", "i32", "i32"],
      then = { function = "func_800FFAB0", args = ["arg0"] } },
  ]
  ```

  ```rust
  let word = call.objects[info].u32_at(0xC);
  if let Some(update) = harness::callback_name(&file, word) {   // None: NULL
      call.stub_with(update, &[actor_ptr.into()]);
  }
  ```

  Values per call (I23, §3): `values` fixes the return value of each call
  (the last repeating; not with `value`), `per_call = n` draws the stub's
  drawn values once per call for its first `n` calls (2 to 256), and
  `step = [low, high]` with `per_call` makes a `u32` or `i32` stub with
  a `value` a counter. Not with `serve`, `then` or an `object`:

  ```toml
  stubs = [
    # fails twice, then succeeds
    { callee = "func_…", args = ["i32", "ptr"], returns = "i32", values = [-1, -1, 0] },
    # answers and writes anew in each of its first four calls
    { callee = "func_…", args = ["i32", { out = "u8[16]" }], returns = "i32",
      value = "random_bool", per_call = 4 },
    # the cycle counter: a drawn start, then 50 to 500 more per reading
    { callee = "func_…", returns = "u32", value = "random", per_call = 8, step = [50, 500] },
  ]
  ```

  The adapter calls the stub as often as the port asks; each call returns
  that call's values.
- Compared are the return value, every state word and how the call ended,
  bit for bit ([R-7.6](RULES.md#7-verification)). A trap of the original
  (floating-point exception, unimplemented operation) must be a panic of
  the Rust function.
- The types are `u32`, `i32`, `u16`, `i16`, `u8`, `i8`, `f32` and `bool`,
  and arrays of them, written `"f32[3]"`, which the function receives as a
  pointer; `asset` and `buffer` (I9) and `display_list` and `cursor` (I6)
  are described below. Narrow integers are passed sign- or zero-extended, as o32 does.
  A struct input is written `"<Layout>*"` and refers to a `[[layout]]` of
  the file:

  ```toml
  [[layout]]
  name = "Camera"
  size = 0x9C
  fields = [
    { offset = 0x4C, type = "ptr", points_to = "Vec3" },
    { offset = 0x7C, type = "u32", range = [0.0, 155.0] },
  ]
  ```

  Fields are scalars, arrays or `ptr`. Ranges may bound integers too. A
  function may return `"ptr"`. Struct state (B-6) starts from random values
  per field. The fuzz codec builds struct inputs the same way (§8).
  A struct input is passed as the start of its object. A pointer into an
  object at an offset (a slot of a state block, such as one marker of a
  pool) is a `ptr` input: generated cases leave it NULL, the test sets it
  to a reference (`object_ref(object, offset)`), and the original receives
  the address it stands for, as the pointer fields and a stub's returned
  pointer do; the candidate receives the reference.
- **ROM content (I9).** Parsers and decompression need real assets: random
  bytes stop at a parser's first check. An `asset` input gives the function
  one asset of the developer's ROM per case, a `buffer` input a zeroed
  output area. The reference is
  [`verification/specs/bt_rom/compression.toml`](../verification/specs/bt_rom/compression.toml):

  ```toml
  setup = ["func_8001D1E0"]   # run after each reset, before every case

  [[function]]
  original = "func_8001C2AC"
  rust = "inflate"
  inputs = [
    { name = "src", type = "asset", form = "stored", select = { compressed = true, encrypted = false }, sample = 300 },
    { name = "dst", type = "buffer", size = "inflated" },
  ]
  budget = 2_000_000          # instructions per call, plus
  budget_per_byte = 500       # this many per byte of the case's assets and buffers
  ```

  - `form`: `stored` (the bytes as the cartridge holds them), `decrypted`
    (type 10 decrypted, still compressed; any other asset as stored),
    `inflated` (the bytes the game's parsers see), or `id` (no bytes: the
    function gets the asset id as a `u32`, for code that loads the asset
    itself through a ROM-DMA stub).
  - `select`: `type = [..]` (the asset types), `compressed` and `encrypted`
    (the table's flag and type 10; encrypted assets are flagged compressed
    too), `ids = [..]`. Without it every nonempty asset. A function has at
    most one asset input; it gets one case per selected asset, its other
    inputs and the state drawn as in random cases (`cases` does not apply).
  - `sample = N`: a fixed-seed sample of N assets that always holds the
    smallest and the largest of each selected type. By default every
    selected asset runs (decision D1); a function whose sweep becomes a
    bottleneck samples, with a comment why. `BT_ORACLE_FULL=1` runs every
    asset anyway; `BT_ORACLE_STEP=n` takes every n-th, only as a first pass
    of a mutation check: a mutant that survives the stepped sweep always runs
    the full sweep, so a survivor is never decided by a thinner sweep (the
    gates leave both unset).
  - `mutate = N`: N mutants of each selected asset on top, with one to four
    bits flipped (fixed seed). Only where the original has an error path
    (decision D3); a spec that sets it says which.
  - `buffer`: `size` is a number of bytes, `"inflated"` or `"stored"` (the
    case's asset in that form).
  - `setup`, in the file or in a function: functions run after each reset
    and before the case, with their own TU allowed, such as the boot-time
    set-up a TU relies on. The case's state is written over what they leave.
  - `budget` and `budget_per_byte`: the instruction budget of a call, for
    functions whose work grows with the asset.
  - A stub with `serve = "rom_dma"` copies the ROM range its arguments name
    into the guest (§3, ROM stubs) and returns 0; `dma = { dst = 0, offset
    = 1, size = 2 }` names the argument registers (these are the defaults),
    or `dma = { bytes = 0x1800 }` a fixed size. The adapter reads the same
    range from `Call::cartridge`. The fixture `port_tests/fixtures/i9_rom.toml`
    shows it.
    A callee that takes the cartridge's bus address instead of a ROM offset
    gets `base` (I27, §3), which is subtracted before the read; the log
    holds the argument as passed:

    ```toml
    stubs = [
      { callee = "func_…", args = ["u32", "ptr"], serve = "rom_dma",
        dma = { dst = 1, offset = 0, bytes = 4, base = 0xB0000000 } },
    ]
    ```
  - A `ptr` field with `points_to_asset = "<input>"` points to the asset of
    the function's asset input (I26, §3), in every case; the input holds
    bytes (not `form = "id"`). Not with `points_to` or `nullable`:

    ```toml
    [[layout]]
    name = "OptionMenu"
    size = 0x250
    fields = [
      { offset = 0x23C, type = "ptr", name = "strings", points_to_asset = "strings" },
    ]

    [[function]]
    original = "gcnewoption_entrypoint_3"
    inputs = [
      { name = "menu", type = "OptionMenu*" },
      { name = "strings", type = "asset", form = "inflated" },
    ]
    ```

    ```rust
    let (asset, _) = ref_object(call.objects[menu].ptr_at(0x23C)).unwrap();
    let table = &call.objects[asset].bytes;          // the asset input's object
    ```

  Assets and buffers are placed in the asset area (§3) one after the other,
  each followed by 64 zero bytes that the original must leave alone: a write
  there is reported (`Observation::overruns`) and is a mismatch, since a
  Rust slice cannot overrun. Both are compared as bytes after the call.
  Pointers into them are references like pointers into structs (§6).
  `Call::address` gives an adapter their guest addresses, for an original
  whose behaviour depends on where its data lie (the inflate's destination
  limit).

  The runner does not read the asset table itself. `port_tests::assets`
  does, with `bt_rom::tables`, `bt_rom::crypt` and `bt_rom::compression`,
  whose oracle tests show them equal to the original over every asset, so
  the inputs are the bytes the game sees (decision D2).

  **Undefined cases.** Where the original's result depends on memory the
  case does not fix (a corrupt stream that reads stale tables), the port may
  stop instead ([porting guide §8](PORTING_GUIDE.md#8-data-from-the-rom));
  the adapter then returns
  `harness::undefined(reason)`. Such a case is counted (`Report::undefined`)
  and not compared, but only for a mutant or a case without an asset: on a
  real asset, which the game sees, it is a mismatch.

  A test of a spec that reads ROM content prints `harness::describe` for a
  mismatch, which names assets by id and output by offset, length and hash
  (decision D5). Asset and buffer inputs are not fuzzed: the fuzz codec
  refuses them, and `mutate` takes that place.

- **Display lists (I6).** A `display_list` input is a display-list cursor
  (`Gfx **gfx`), a `cursor` input a cursor into a byte buffer such as the
  matrix pool (`Mtx **mtx`). `size` is the size of the buffer in bytes; it
  must hold what the function writes (whole commands of 8 bytes for a
  display list). A cursor that lives in a struct is a field of the same
  type in its layout, and through a block state word (I10) a cursor in a
  global:

  ```toml
  verification = "command_list"

  [[layout]]
  name = "Draw"
  size = 0x20
  fields = [
    { offset = 0x08, type = "display_list", size = 0x200 },   # Gfx *dl
  ]

  [[function]]
  original = "func_…"
  rust = "draw_sprite"
  allow = ["osVirtualToPhysical"]
  inputs = [
    { name = "gfx", type = "display_list", size = 0x800 },
    { name = "mtx", type = "cursor", size = 0x400 },
    { name = "image", type = "Image*" },
    { name = "x", type = "i32", range = [0.0, 320.0] },
  ]
  ```

  In a case, a cursor input is two objects: the buffer (`@display_list` or
  `@cursor`) and then the cell (`@cell`), which the input refers to. A
  cursor field refers to its buffer, an object after the struct. The
  adapter hands the Rust side's output over through the call:

  ```rust
  let gfx = Cursor::input(&call.inputs[0]);          // or Cursor::field(object, 0x08)
  let mtx = Cursor::input(&call.inputs[1]);
  let matrix = call.write(mtx, &matrix_bytes);       // bytes at the cursor; returns their reference
  call.emit(gfx, &[
      Command::words(0xE700_0000, 0),                                  // two data words
      Command::address(0xDA38_0003, Operand::token(matrix)),           // a pointer into the case
      Command::address(0xDE00_0000, call.global("D_80123310", 0)),     // a pointer into the build's data
  ]);
  ```

  `emit` appends to the list of the cursor's buffer and moves the cursor
  on, as `(*gfx)++` does; the commands of all calls for one buffer are the
  list. A command is its first word and an operand: a data word (also for
  a segmented address and for NULL), a reference to an object of the case
  (`Operand::token` of an `object_ref`, the same token as in struct
  fields), or a global of the build by symbol and offset (`call.global`).
  A Rust display-list type encodes itself to these. Which word of the
  original's commands is an address follows from the opcode (§6).

  A mismatch is described by `harness::describe`: the lengths, where the
  cursors ended, and the first differing command by index and opcode with
  both sides decoded, for example `first difference at command 3: original
  G_SETTIMG w0=0xfd48012f (fmt 2, siz 1, width 304) w1=object 2+0x0,
  candidate G_SETTIMG ... w1=object 2+0x8`. In a case with an asset only
  the opcodes are named (decision D5 of I9). The fuzz codec takes cursor
  inputs (a cursor needs no bytes of the engine).

The Rust side is reached through an **adapter** per module (in the
runner's `port_tests` crate). It builds the Rust state from the state words
and inputs, calls the function the `rust` field names, and writes the state
words and the arrays back.

One driver per engine runs these specifications: the test driver in
`cargo test`, and the crossfuzz target with its byte codec (§8); cargo-fuzz or
another engine would be a further driver. Inputs the fuzzer
finds interesting are kept as a regression corpus
([R-7.7](RULES.md#7-verification)).

## 5. Verification kinds per TU

Not every function can be checked the same way. Each TU has a `verification`
kind in the mapping, which can be overridden per function
([R-6.5](RULES.md#6-provenance-and-documentation)):

| Kind | Meaning | Typical TUs |
|---|---|---|
| `pure` | Pure function: input → output, no global state. Fuzzed directly. | maths, decompression, checksums, parsers |
| `snapshot` | Reads and writes a defined state: build a state, load it into both sides, run, compare the state. Needs the type catalogue. | player components, actor components, camera components |
| `trace` | Only meaningful in the context of the running game: frame-by-frame comparison against recorded runs (§7). | main loop, boss fights, minigames, state machines over many frames |
| `command_list` | The output is a display list or an audio command list: compare the lists (§6). | game-side graphics and audio code |
| `manual` | Cannot be checked automatically; the entry gives the reason. | hardware-near parts, debugger |
| `none` | Not ported. | `none::*`, overlay loader, defrag |

**Mapping fields:** `verification` per `[[tu]]`, and per-function overrides
such as `[[tu.verify_override]] function = "…", verification = "…"`. The first
values were suggested automatically from the target module (`bt_core::math` →
`pure`, `bt_render::*` → `command_list`, `none` → `none`, everything else →
`snapshot`); a TU split across modules of different kinds got the kind of the
target with the most functions. These values carry
`verification_source = "auto"`, so it stays visible that nobody has checked
them yet. The generated TU maps show the kind in a "Verify" column, with a
summary per kind; TUs whose targets suggest different kinds are listed there,
because their smaller parts will need overrides.

How the starting state for `snapshot` tests is produced (random from the type
catalogue, from real memory dumps, or both) is open
([B-6](ARCHITECTURE.md#6-open-questions)).

## 6. Equivalence boundaries

"Equivalent" needs a checkable output per subsystem. For graphics
and audio in phase 1 ([ARCHITECTURE §2.1](ARCHITECTURE.md#21-phases)), that is
not the picture or the sound, but the **command list** the code produces.

| Subsystem | What is compared |
|---|---|
| Maths, decompression, checksums, parsers | return values and output buffers, bit-exact |
| Game logic (player, actors, camera, collision) | the state after the call: every field of the touched structs and globals, bit-exact (through the type catalogue) |
| Graphics, game side | the **display list**: the sequence of GBI commands with their parameters. Pointers in the list are normalised to what they reference (vertex data, matrices, textures) instead of addresses |
| Audio, game side | the **audio command list** or the calls into the synthesis, normalised in the same way |
| Audio engine (sequencer, sound player) | the sequence of events and the command list per frame |
| Platform (phase 2) | picture and audio comparison with tolerance: a set of rules of its own, not part of "verified" in the sense of R-7 |

**Addresses are never part of equivalence.** What counts is the content they
point to. That holds for display lists as much as for pointers in structs.

**Display lists in the runner (I6).** The list of the original is read from
the cursor's buffer (§3) as F3DEX2 commands (the build defines
`F3DEX_GBI_2`). Where a command carries an address, it is its second word:

| Opcode | Command | The second word |
|---|---|---|
| `0x01` | `G_VTX` | address |
| `0xD6` | `G_DMA_IO` | address |
| `0xDA` | `G_MTX` | address |
| `0xDB` | `G_MOVEWORD` | index `G_MW_SEGMENT`: the base of a segment, a physical address; any other index: data |
| `0xDC` | `G_MOVEMEM` | address |
| `0xDD` | `G_LOAD_UCODE` | address |
| `0xDE` | `G_DL` | address |
| `0xE1` | `G_RDPHALF_1` | an address when the next command of the list is `G_BRANCH_Z` or `G_LOAD_UCODE`; else data (the half of a texture rectangle) |
| `0xFD`, `0xFE`, `0xFF` | `G_SETTIMG`, `G_SETZIMG`, `G_SETCIMG` | address |

Every other command is data in both words. An address word is normalised
by the rules of every pointer:
- a KSEG0 or KSEG1 pointer, or a physical address (top byte 0, as
  `osVirtualToPhysical` and `OS_K0_TO_PHYSICAL` make them), is the same
  pointer. It becomes the object of the case it points into and the offset
  (also a block of the served heap, and the list's own buffer or the matrix
  pool), or else the symbol of the build's data it points at and the offset
  (the nearest symbol at or below the address, the same on both sides). A
  pointer to neither stays the word it is, and so differs from anything
  the candidate names;
- a segmented address (segment 1 to 15 in the top byte) is content and
  stays as it is. Which data a segment holds is known from the segment
  bases the same list or an earlier one sets, which are compared as
  pointers;
- NULL stays 0.

Limits, each visible as a mismatch rather than hidden:
- A `G_RDPHALF_1` that is the last command a function writes is data, also
  when its caller writes the `G_BRANCH_Z` after it.
- Only F3DEX2 is read. S2DEX commands, which share opcodes with it, would
  need the microcode as part of the specification.
- The tag of `gDPNoOpTag` is not followed.

Some rendering tricks change gameplay (depth readback, render to texture,
frame pacing; [ARCHITECTURE §4.8](ARCHITECTURE.md#48-some-rendering-tricks-change-behaviour)).
Their game-side effects are part of the game-logic comparison, not of the
picture.

## 7. Traces

Some behaviour only shows in the running game: the main loop, boss fights,
minigames, and state machines over many frames. These are checked against
recordings of the original (`trace` kind).

**A recording** holds, per frame, the controller inputs, the number of VI
retraces, and RAM dumps or selected struct states. Recordings are input
sequences and states measured on the developer's machine; replaying them needs
the developer's ROM. Which tool records them is open
([B-5](ARCHITECTURE.md#6-open-questions)): an existing emulator with scripting
or savestates, the MIPS runner grown into a partial emulator, or a hybrid in
which an emulator records and the runner replays single functions from the
recorded states. This is to be decided in phase 1, once the first `snapshot`
tests run.

**Frame timing** *(open, [B-4](ARCHITECTURE.md#6-open-questions))*. The game
logic uses the VI retraces of the last frame as its timestep, and the game
changes the retraces per frame itself (map markers, cable car, cannon, bubble
elevator). Lag frames therefore change the logic. Suggested direction:

- The timestep is an input of the logic, not wall-clock time:
  `World::step(dt_retraces, input)`.
- Trace tests replay the recorded retraces per frame, so the Rust version runs
  deterministically the same, however fast the PC is.
- In the port (phase 2), the platform layer decides which retrace values it
  supplies: "as on the N64 without lag", "as on the N64 with measured lag", or
  interpolation for rendering. That is a port question, not a refactoring
  question.
- The Jiggywiggy puzzle's time limit runs on `osGetCount` (real time). It is a
  separate input, "real-time ticks".

**Glitch traces** ([R-2.5](RULES.md#2-source-of-truth)). Known
speedrun glitches and tricks are collected as trace tests
(`tests/traces/glitches/`). Each entry describes the glitch briefly, names the
functions and TUs involved, and has a recording. A glitch trace that stops
reproducing after a change is a regression, even if every other test passes.
See also [`DEVIATIONS.md`](DEVIATIONS.md).

## 8. Tooling and the fuzz engine

- **crossfuzz** ([B-2](ARCHITECTURE.md#6-open-questions), answered
  2026-11-04). Its coordinator drives every target as a process: a small
  pipe protocol and one shared-memory file holding input, output and a
  64 KB coverage bitmap. Nothing requires a compiler-instrumented target,
  so the MIPS runner is a target of its own:
  - The original side reports the edges of the MIPS code it runs (AFL
    model, from the runner's block hook).
  - The Rust side is a second target. In the trial it reports no coverage;
    SanitizerCoverage can be added.
  - Both sides decode the engine's bytes into a case of the harness
    specification with the same codec and encode return value, state and
    the way the call ended with the same encoding, so the comparator is
    `byte_equal`.

  The runner workspace builds both sides into one binary,
  `crossfuzz_target`. The crossfuzz Rust crate only wires
  SanitizerCoverage, so the target maps the shared memory a second time
  for the guest bitmap; a small upstream hook would remove that.

  **The target** runs any entry of any ported module: `--module` names the
  module (the registry `port_tests::MODULES` gives its specification and
  adapter), `--function` the original and `--rust` the Rust function where
  the port splits one by use. Other sides of the same binary list the
  entries, write the special-value cases as seeds, print the input size,
  and replay a finding with both observations.

  **The codec** (`harness::decode_case` and `encode_case`) reads the
  engine's bytes as 32-bit words in the order of the specification: state
  first, then inputs. Struct inputs and state blocks are built from their
  layouts as for the oracle test, nested objects included. A word becomes
  a value inside the blueprint: a value inside its range is taken as it
  is, a word with the bits of a special value is that value, and anything
  else is mapped into the range. So every input lies in the domain the
  oracle test covers, and the special-value cases are the seeds. Every
  seed of every module survives encoding and decoding unchanged (test
  `fuzz_codec`).

  **B-10 in campaigns.** The oracle test already proves and counts each
  module's B-10 divergences, and DEVIATIONS §5 judges them (§4, the `b10`
  switch). A campaign looks past them in two ways:
  - The Rust side runs with flush-to-zero set on the host (side
    `rust-ftz`), a measurement aid, not a design of the port.
    Denormals-are-zero stays off: the console reads a subnormal operand
    as it is where it does not stop on it (a compare), and with it a
    campaign found `sign_or_zero` to differ where it agrees.
  - For a function whose B-10 divergence is accepted (`b10` switch on), the
    codec keeps nonzero floats below 2⁻³⁰ out of the inputs, as random
    cases never produce them. A function without the switch gets them, so
    a campaign still finds new B-10 cases; side `rust` (no flush) looks for
    them on purpose.

  Without the second rule, the calibration on `bt_core::math::geometry`
  (60 seconds per entry) found eight inputs, all of known classes:
  results flushed at the rounding limit (the console flushes before
  rounding, the host after) and a 0/0 trap after a flushed length. With
  it, all 20 entries agree.

  **When it is used** ([D-22](ARCHITECTURE.md#decision-log)). The review
  of a module stays as it is: the oracle test and the mutation check.
  Crossfuzz is a polish phase at the end of the project, once every wave is
  done: one campaign per specification entry of every module (one worker
  each, 60 seconds or more, several at a time, at a low priority). During
  the waves a single campaign is run only where a review needs it, for
  example to search around a finding. Each finding is replayed and sorted:
  - a class already accepted in DEVIATIONS: noted there if it is new;
  - a runner artefact: fixed in the runner, with a regression test;
  - a port bug: fixed, and the input becomes a case of the oracle test
    ([R-7.7](RULES.md#7-verification)).

  The codec round trip (`fuzz_codec`) runs with the runner's tests and the
  fuzz registry grows with every adapter, so the tools stay ready for that
  phase. Porters do not fuzz.

  **Catch-up of 2026-11-08** over every module ported by then (stage P and
  wave 1 packages 1 and 2: 9 modules, 355 entries, 60 seconds each, about
  14 million executions). It decided D-22:
  - No port bug. The oracle tests had found everything that is not B-10
    or a trap.
  - Two inputs of zeros reach a 0/0 trap that the port turns into NaN,
    both known and listed in DEVIATIONS §1 (`remap_unchecked`,
    `sine_between`).
  - One new B-10 case: `vec3::dot`, a product of a value near 10⁻³⁸ and a
    factor below 1, which the special values do not combine (DEVIATIONS
    §5).
  - Two findings of the tooling, both fixed: a runner artefact after a trap
    in a delay slot (§3) and denormals-are-zero on the Rust side (above).

  **Trial on the RNG** (2026-11-04, the first campaign):
  - About 350 executions per second per worker; copying memory per call
    dominates. With store tracking (I12) a campaign now runs 600 to 830.
  - A deliberately injected off-by-one was found within seconds, with a
    minimised input and both outputs.
  - Against the port as it is, crossfuzz found a divergence that the 500
    random cases per function had missed: `func_800DC178` with `lo` just
    above the smallest normal float. The console flushes the subnormal
    product to zero; the host keeps it. That is B-10. With flush-to-zero
    set on the host, 66,000 executions agree.
  - Lesson: fuzzing reaches the edges of the value range, where uniform
    random cases do not.
- **Engine independence:** the harness specifications (§4) are the stable
  part. cargo-fuzz, AFL++ or an own tool can replace the engine through
  an adapter, without rewriting the tests ([R-7.5](RULES.md#7-verification)).
- **Every pull request** builds and passes `cargo test`, `cargo clippy` and
  `cargo fmt --check` ([R-7.8](RULES.md#7-verification)).
- **Integer overflow** is checked in every test (`overflow-checks = true`
  in `[profile.test]` and, for the oracle tests that run with
  `cargo test --release`, in the runner's `[profile.release]`), so every
  unintended overflow fails ([R-4.5](RULES.md#4-rust-code)).

## 9. Open questions

The questions are kept in one place,
[`ARCHITECTURE.md` §6](ARCHITECTURE.md#6-open-questions). Those that concern
verification:

| # | Question |
|---|---|
| B-1 | Technology of the MIPS runner. **Decided:** Unicorn with VR4300 corrections (§3, D-16) |
| B-2 | Can crossfuzz take an external target with its own coverage reporting? **Yes** (§8) |
| B-3 | How are callee boundaries fixed per function, and who maintains the stubs? **Decided** (R-7.4, §3) |
| B-4 | Frame timing: how does the timestep enter the logic, and how do traces replay lag? |
| B-5 | Tool for recording traces |
| B-6 | How is the state for `snapshot` tests produced: random from the type catalogue, or from real dumps? |
| B-7 | What the original does on float-to-int overflow and on integer division by zero on the target hardware. **Answered**, see §3 "Hardware behaviour" |
| B-10 | Flush to zero on the host for subnormal float results, as the console's FS bit does. **Decided:** per module, with exceptions where they make sense (ARCHITECTURE §6) |
