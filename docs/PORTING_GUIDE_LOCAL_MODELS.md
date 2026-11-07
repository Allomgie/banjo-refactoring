# Porting guide for local models

Status: **optional draft**, under evaluation
([PORTING_GUIDE O-9](PORTING_GUIDE.md#12-open-points)). The default way to
port remains a porter agent working from [`PORTING_GUIDE.md`](PORTING_GUIDE.md)
(D-17). This guide describes a variant: an open-weight model writes the first
port of each function in a loop with the checks. It runs on the developer's
machine or on a rented GPU.

This guide supplements the porting guide; it does not replace it. Everything
there and in [`RULES.md`](RULES.md) applies unchanged. This guide covers only
what differs when the translator is a model without tools:
- it cannot read files or run tests itself;
- it sees only what the prompt and the feedback give it.

It was written from a test with Qwen3.8-27B (4-bit quantised, llama.cpp) in
November 2026. Model-specific settings are marked as such.

## Contents

1. [Roles](#1-roles)
2. [Data boundary](#2-data-boundary)
3. [The model server](#3-the-model-server)
4. [The loop per function](#4-the-loop-per-function)
5. [The prompt](#5-the-prompt)
6. [Feedback](#6-feedback)
7. [Open questions](#7-open-questions)
8. [Known weaknesses](#8-known-weaknesses)
9. [Measuring](#9-measuring)

---

## 1. Roles

| Step | Who | What |
|---|---|---|
| Preparation | coordinator (or a porter agent), never the model | The dossier ([§4](PORTING_GUIDE.md#4-inputs), `tools/dossier.py`). The specification and adapter (`tools/spec_skeleton.py`, [VERIFICATION §4](VERIFICATION.md)). The design decisions of the module: types, signatures where they matter to callers, module boundaries. The module doc |
| Translation | the model | One function at a time, in the loop of [section 4](#4-the-loop-per-function), until the oracle is green and clippy is clean |
| Report | coordinator | The findings report ([§9](PORTING_GUIDE.md#9-the-findings-report)), with the model's open questions |
| Review | coordinator, then the author | As for any port ([R-8.2](RULES.md#8-way-of-working)) |

The specification comes first, and the model does not write it. Without the
oracle in the loop a draft can compile and pass clippy and still be wrong.
In the test, 1 of 12 functions was wrong until the oracle reported it. A model
that wrote its own test harness could also miss its own misreadings.

## 2. Data boundary

- **What the model server receives:**
  - the decomp C of the function and the head of its file (public source);
  - Rust code of this repository;
  - mapping data;
  - compiler, clippy and oracle messages.
- **What stays on the developer's machine:** the ROM, the build of the
  decomp, and everything produced from them
  ([R-1.7](RULES.md#1-legal-boundary-the-rom)). This holds also when the
  model runs on a rented GPU. Build, clippy and the oracle run locally;
  only text goes to the model.
- **Where prompts, answers and drafts live:** outside this repository,
  because they quote the decomp ([R-1.9](RULES.md#1-legal-boundary-the-rom)).

## 3. The model server

- **API:** an OpenAI-compatible chat API, for example `llama-server`
  (llama.cpp) locally or vLLM on a rented GPU.
- **Thinking:** on.
- **Sampling:** the values from the model card. For Qwen3.x in thinking
  mode that is temperature 1.0, top_p 0.95, top_k 20. Low temperatures make
  thinking models repeat themselves.
- **Thinking budget:** set one, and a message that asks for the final
  answer when it runs out (llama.cpp: `--reasoning-budget`,
  `--reasoning-budget-message`). Without a budget, long thinking hits the
  answer limit, and the round ends without code. For Qwen3.8-27B, 12000
  tokens of thinking within a 16000-token answer worked.
- **Context:** at least 32k tokens per conversation.
- **Earlier thinking stays in the conversation.** Send the reasoning of
  every earlier answer back with that answer, and switch the chat
  template's option on. For Qwen that is `"chat_template_kwargs":
  {"preserve_thinking": true}`, plus the `reasoning_content` field on each
  earlier assistant message.

  Check this once per model and template with a probe. Put a fact only into
  the thinking of an earlier answer: the model must recall it with the
  thinking kept, and not without it. Kept thinking also lets the server
  reuse its prompt cache across rounds.

## 4. The loop per function

1. **Ask:** the prompt of [section 5](#5-the-prompt), plus the conversation
   so far.
2. **Extract:** the one `rust` code block of the answer.
3. **Format:** with `rustfmt`, using the workspace's edition.
4. **Insert:** in a scratch worktree, in place of the function, or into the
   module.
5. **Build:** `cargo build`.
6. **Lint:** `cargo clippy -- -D warnings`. Count only the findings inside the
   inserted code, because an import that the function no longer needs is not
   its fault.
7. **Test:** the module's oracle test, with its result filtered to this
   function.
8. **Finish:** done when the oracle is green and clippy is clean. Otherwise
   send the feedback of [section 6](#6-feedback) and go back to step 1.

**Rounds are unlimited**, as for a porter. A function stops without success
only in two cases:
- **The model repeats itself:** it gives code it already gave, three times
  in a row. The same code gets the same feedback, so this is a loop.
- **The conversation no longer fits the context:** the thinking of the
  oldest rounds is left out first, and the answers stay. Only when that is
  not enough does the function stop.

A stopped function goes to the coordinator.

**Order:** callees before callers, layer by layer along the call graph.
The functions of one layer are independent and can run in parallel. The
checks then wait in a local queue.

**What a function sees of earlier functions:** for each callee that is
already ported, its Rust signature and its whole doc comment.

## 5. The prompt

**The system prompt** states the rules of [RULES.md](RULES.md) and of
[§6](PORTING_GUIDE.md#6-translating) and [§7](PORTING_GUIDE.md#7-names-and-types)
of the porting guide that a single function needs. It states nothing else.
A rule that is not a project rule costs the model thinking time on every
function. A test rule "write the outputs in the C's order" did exactly that.
The rules:

- **Results:** the same, bit for bit. Float operations keep their order and
  grouping: no fusing, no reordering, no algebraic rewriting
  ([R-4.5a](RULES.md#4-rust-code)).
- **Statement order:** free wherever the results cannot differ. A `&mut`
  destination never overlaps a `&` source, so the order of independent
  stores does not matter. Order is behaviour only in four cases:
  - float operations;
  - calls with effects ([§6.3](PORTING_GUIDE.md#63-order));
  - loops over game data ([R-4.10](RULES.md#4-rust-code));
  - where the C reads a value again after writing it.
- **Quirks:** kept, for example a missing argument that works because a
  register still holds a value. Bugs are not fixed
  ([R-2.3](RULES.md#2-source-of-truth)).
- **Statements:** same results do not mean the same statements. Do not copy
  redundant assignments, dead stores or temporaries that only reflect the
  C or the compiler's register use.
- **Callees:** use their Rust API; never reimplement one.
- **Literals:** Rust literals (`0.5`, `1e-6`, `1e-6_f32`), never the C suffix
  `f`.
- **Constants:** a literal with a meaning becomes a named `const` with a doc
  comment.
- **Conversions and integers:** float-to-integer conversions follow
  [R-4.5b](RULES.md#4-rust-code), and integer wrap-around follows
  [R-4.5](RULES.md#4-rust-code).
- **Docs:** written for a reader of the Rust:
  - what the function computes;
  - what the parameters and the result mean (units, ranges, conventions);
  - edge cases and kept quirks;
  - what the callers use it for;
  - a `# Panics` section where a callee can panic.

  Use mathematically correct terms. Nothing about the C declaration,
  register use or the compiler. Then `#[doc(alias = "func_…")]`.
- **Clean code:** clippy-clean and rustfmt-formatted. No `unsafe`, no
  `unwrap`, no new dependencies.
- **The answer:** exactly one `rust` code block with the function and its
  constants.

**The user prompt, per function:**

- **The C function:** its definition (the extractor must skip prototypes
  declared earlier in the file) with the comments above it, and the head
  of its file (declarations, typedefs, macros).
- **The file and the callers:** what the TU contains (its mapping summary),
  and where the function is called (calling files with their mapping name
  and summary, and callers in the same file). Say "no direct call" rather
  than "unused", because calls through pointers are not seen.
- **The signature:** the Rust signature, if the preparation fixed it.
  Otherwise the rules for choosing it ([§7](PORTING_GUIDE.md#7-names-and-types)).
- **The module:** its `use` lines, the module doc, its constants and the
  types involved.
- **The callees:** their Rust API with the whole doc comment, `# Panics`
  included, not just the first paragraph.
- **Notes from the dossier:** for example, which parameter a missing argument
  stands for.

## 6. Feedback

Each failed round sends one message with:
- **Compiler errors:** the lines that are errors, not the whole build log.
- **Clippy findings:** their line numbers counted within the model's code
  block.
- **Oracle differences:** only this function's. Lines of other functions
  and the totals of the test run confuse the model.
- **Notes:** when the code repeats an earlier round ("the same code as in
  round k, and it fails in the same way"), and when the answer hit the
  token limit before its code block.

## 7. Open questions

Design points the model cannot settle go into the answer as
`OPEN QUESTION: …`, outside the code block. Examples:
- a type that looks wrong;
- a function that seems to belong to another module;
- a quirk that may be a bug.

The model takes a provisional choice and says so. The questions are
collected per module for the review, and nothing is decided silently
([§10](PORTING_GUIDE.md#10-when-to-stop-and-ask)).

## 8. Known weaknesses

Seen in the test. The review checks for them first.

- **Literals:** the C literal suffix `f` in Rust (`0.5f`). It does not
  compile, and the compiler output fixes it.
- **Dead stores:** dead stores and temporaries of the C copied as "needed
  for bit-matching".
- **Missing arguments:** mapped to the wrong parameter when the module doc
  was not in the prompt. The oracle found it.
- **Docs:**
  - details of the C declaration instead of meaning;
  - names taken from misleading C parameter names ("stick" for a normal);
  - terms used wrongly (`discriminant` for `4ac`).
- **Overthinking:** at the highest effort without a thinking budget.
  Re-checking the same details until the answer limit cost about half the
  model time of a night.
- **Noise:** redundant parentheses that the C has, and needless suffixes
  (`0.0_f32`). Harmless, and smoothed in the review.

## 9. Measuring

**Per function, record:**
- the rounds and the result of each;
- the model time and the tokens;
- the clippy count;
- whether the function stopped without success, and why.

**Per module, compare** with the porter's result on the same functions:
- the oracle result;
- the rounds and the time;
- the review effort for code and docs.

That comparison decides O-9. The harness used in the test is not part of
this repository yet.
