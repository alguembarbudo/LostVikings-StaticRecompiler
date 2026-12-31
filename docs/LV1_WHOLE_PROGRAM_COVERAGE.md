# LV1 whole-program static coverage — work plan

Status: **inventory design / evidence boundary**, not a claim of whole-program coverage.
Base: `f2f3e05` (PR #3 worktree snapshot supplied for this task).
Target: original hash-identified LV1 `VIKINGS.EXE`, SHA-256
`7EB81EC3C39BD96145671EC8616D48FBBC27C779485B61936DB38F962F79B21B`.

## Why this work exists

The current AOT proof is function-slice based. Candidate A, B, C-K and
`candidate_79fb` establish that selected real instruction ranges can be
decoded, lowered and emitted, with differential tests for their documented
contracts. They do **not** establish that every executable path in LV1 has
been discovered or translated.

The next compiler milestone is whole-program coverage, not another arbitrary
hand-picked function. This document defines the coverage model and the
machine-readable inventory that should be produced by a future read-only
analysis pass.

## Evidence boundary

Known from committed artifacts:

- MZ load image: file size 142224 bytes, header 0x200, load image 0x22990 bytes.
- Entry is CS:IP 0000:0000 relative to the load segment.
- Initial stack is SS:SP 2289:0100 relative to the load segment.
- 93 relocation entries exist; the committed MZ verifier checks their targets.
- The repository currently has verified instruction slices for Candidate A,
  Candidate B, pure-init Candidates C-K, and 0x79FB..0x7A43.
- The current CLI accepts candidate slices or caller-supplied hex bytes; it is
  not yet a whole-executable discovery/translation driver.

Not established by those artifacts:

- A complete set of executable function boundaries.
- A complete set of direct and indirect control-flow edges.
- A complete set of interrupt/callback entry points.
- A proof that all executable bytes have been classified as code or data.
- Full translation coverage or an executable native image for the game.

Do not infer code from a raw linear sweep alone. Embedded tables, jump tables,
inline data, overlays and indirect transfers can make a linear decode
misclassify bytes. Keep each discovered edge tied to source bytes and a
confidence level.

## Required output artifacts

The whole-program analyzer should eventually generate:

1. `LV1_CODE_MAP.json`: immutable input identity, MZ/load mapping, classified
   ranges, provenance and confidence.
2. `LV1_FUNCTIONS.json`: candidate function entries, discovered callers,
   direct callees, unresolved indirect edges, and evidence references.
3. `LV1_TRANSLATION_COVERAGE.json`: per-range instruction counts and statuses:
   translated, partially translated, unsupported, data, or unresolved.
4. Human-readable Markdown summaries derived from those JSON artifacts.

Do not hand-author guessed function lists. Generated records must retain
original file offset, load-image offset, logical segment:offset when known,
raw bytes, decoded instruction, and edge provenance.

## Analyzer phases

### Phase 0 — loader coordinates

Reuse the verified MZ parsing logic, but make coordinate systems explicit:

- file offset;
- load-image offset (file offset minus 0x200 for image bytes);
- relative segment:offset;
- relocated runtime linear address (only where the loader model proves it).

Preserve all 93 relocation entries as original segment:offset pairs. Do not
collapse them into a single assumed segment.

### Phase 1 — seed roots

Seed only evidence-backed roots:

- MZ entry point;
- documented interrupt/vector installation targets;
- statically proven callback registrations;
- direct call targets reached from already trusted code.

Mark each root's provenance. Do not promote strings or arbitrary relocation
targets to code without corroboration.

### Phase 2 — recursive traversal

Decode from each trusted root and enqueue only proven direct control-flow
targets. Record fallthrough edges and stop at returns, unconditional branches,
or unresolved transfers. For every decode failure, preserve the exact offset,
byte and reason.

Indirect calls/jumps are unresolved edges until their target sets are
recovered from data-flow, tables, or runtime evidence. Never silently guess.

### Phase 3 — overlap and data classification

Detect overlapping decode interpretations, code/data collisions and targets
inside the middle of another instruction. Keep conflicts unresolved and
report them. A linear sweep may be used as a secondary diagnostic, never as
the sole source of function boundaries.

### Phase 4 — translation coverage

For every reachable instruction, report:

- decoder support;
- IR lowering support;
- C backend support;
- AArch64 backend support;
- runtime service dependencies;
- differential proof status.

A range is **native-ready** only if all its instructions and all outgoing
control-flow/runtime dependencies are accounted for. A successful object
compile alone is not proof of semantic correctness.

## Immediate implementation sequence

1. Extract MZ parsing/relocation coordinates into a reusable read-only module
   (without changing current candidate semantics).
2. Add a recursive direct-CFG discovery command over the load image with
   explicit roots and fail-closed decode errors.
3. Add tests using synthetic byte buffers for relative call/jump targets,
   branch fallthrough, return termination, overlap detection and address
   coordinate conversion.
4. Run the analyzer against the hash-identified original executable through
   the existing `LV1_EXE` runtime path; do not add the executable to Git.
5. Review unresolved indirect edges and interrupt/callback roots before
   claiming function coverage.
6. Only then prioritize opcode gaps by reachable instruction frequency and
   call-graph centrality, not by arbitrary opcode lists.

## Acceptance criteria

- The analyzer is deterministic and read-only.
- Every emitted code range has source-byte provenance and a confidence label.
- Direct edges have exact source instruction bytes and computed targets.
- Unknown/indirect destinations remain explicit unresolved records.
- Code/data overlaps are reported, not auto-resolved.
- Existing candidate differential tests and AArch64 object checks remain green.
- The report distinguishes discovered code from translated code and from
  semantically validated code.

## Current limitation of this handoff

This task environment can inspect the public GitHub repository but does not
have the user's local `VIKINGS.EXE` bytes or Windows build environment.
Therefore no whole-file code map, decoder coverage count, local Cargo result,
or PowerShell pipeline result is claimed here. Those require the original
executable to be supplied at runtime on the user's machine (read-only).
