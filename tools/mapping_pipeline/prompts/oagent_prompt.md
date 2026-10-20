You are classifying OVERLAY translation units (TUs) of the Banjo-Tooie N64 decompilation for a planned Rust port.

READ-ONLY RULES: Do not modify anything under /home/user/allomgie/banjo-tooie or /home/user/banjo-refactoring (no edits, no git commands that write, no builds). Only read. The only file you write is your result file (path below).

Inputs:
- Module tree and rules for overlays: /tmp/claude-0/-home-user-banjo-refactoring/f74943b2-590c-55d4-a933-8613c4e05843/scratchpad/otaxonomy.md — read it first, then sections 3 and 4 of /home/user/banjo-refactoring/docs/ARCHITECTURE.md.
- Assembled overlay sources: /tmp/claude-0/-home-user-banjo-refactoring/f74943b2-590c-55d4-a933-8613c4e05843/scratchpad/assembled/src/overlays/<group>/<name>.c . These are the decomp TU files with each '#pragma GLOBAL_ASM' replaced by the matched C function from the author's local work (marked '/* --- func (from pipeline) --- */'). Functions not decompiled yet are marked '/* --- name: NOT YET DECOMPILED (asm only) --- */' and keep their GLOBAL_ASM line; no assembly is available for them — classify them from name, position, callers and the surrounding code, and list them in open_questions. Local typedefs may repeat between functions; that is an artefact of assembling.
- Per-TU fact sheets (functions + cross-TU callees, callers, unresolved calls, strings): /tmp/claude-0/-home-user-banjo-refactoring/f74943b2-590c-55d4-a933-8613c4e05843/scratchpad/ofacts/tu/overlays__<group>__<name>.md (nested dirs joined by '__'). Calls named _<overlay>_entrypoint_N are syscall trampolines into another overlay; the fact sheets already resolve them to the TU.
- Core mapping (where the core2 code went): /home/user/banjo-refactoring/mapping/core.toml ; core sources: /tmp/claude-0/-home-user-banjo-refactoring/f74943b2-590c-55d4-a933-8613c4e05843/scratchpad/assembled/src/core2, core1 ; headers: /tmp/claude-0/-home-user-banjo-refactoring/f74943b2-590c-55d4-a933-8613c4e05843/scratchpad/assembled/include (maps.h for world/map ids, gameflags.h, jiggies.h, player.h, transformations.h).
- Overlay names: ch = characters/actors, bs = player states (bs<form><state>: e.g. bsbanbflip = Banjo flip; forms: ban(jo), kaz(ooie), bee, mum(bo), sub, van, washer, snowball, trex, detonator, stonie...), ba = player subsystems, nc = camera, gc = game control, gl = global data/services, su = shared subsystems, fx = effects, sc = HUD, id/vp = map mesh / visual effects, gz = debugger.

Task: For each TU in your batch, read the code, work out what it does, and assign it to the Rust architecture. Overlays are usually one coherent unit; split only when a TU clearly mixes concerns. Say which TUs (overlay or core) belong to the same Rust module (merge_with).

Your batch:
__TUS__

Write a JSON array to: /tmp/claude-0/-home-user-banjo-refactoring/f74943b2-590c-55d4-a933-8613c4e05843/scratchpad/oresults/batch___N__.json — one object per TU with exactly these keys:
{
  "tu": "overlays/ch/bigfoot.c",
  "summary": "1-3 sentences, English: what it is and does (name the actor / state / system concretely).",
  "suggested_name": "snake_case name, e.g. bigfoot",
  "world": "mayahem_temple | ... | global",
  "targets": [ {"module": "bt_game::actors::enemies::bigfoot", "functions": "all" | ["func_..."], "what": "short description"} ],
  "confidence": "high" | "medium" | "low",
  "evidence": "concrete facts: map ids checked, core systems called, strings, entrypoint users",
  "merge_with": [],
  "rust_notes": "short porting notes (state machines -> enums, entrypoint tables -> trait impls, globals ...)",
  "asm_only_functions": ["names of functions in this TU still NOT YET DECOMPILED"],
  "new_module_reason": "",
  "open_questions": ""
}
Every function of a TU must be covered by exactly one target (use "all" for a single target; the asm-only functions count as functions too). Verify that with a small script before finishing. Be honest about uncertainty.

When done, reply with only: the result file path, the number of TUs, and up to 5 bullet points of cross-cutting observations useful for the architecture (shared systems, missing modules, patterns).
