# Differential oracle contract — first LV1 recompilation PoC

Status: **specification only**. This contract does not claim Candidate A is validated and does not define a guessed DOS runtime ABI. It becomes executable only after the candidate's decode, state model, and supported domain are independently established.

## Purpose

Compare a reference execution of the original guest instruction sequence against a lifted/translated implementation over the same explicitly initialized guest state. The test must distinguish semantic equivalence from “both returned a plausible value.”

## Test case must identify

Every case is reproducible and records:

- Source executable SHA-256 and candidate byte range.
- Golden decode revision/hash and boundary evidence.
- Guest execution model (CPU mode, segment values/bases, address translation, memory permissions, stack model).
- Input state seed and serialized state snapshot.
- Supported-domain predicate and reason the case is in-domain.
- Reference engine/version and how it executes guest semantics.
- Generated IR/backend artifact identity, if applicable.
- Expected outcome class: normal return, guest exception/trap, or explicitly unsupported input.

## Explicit guest state

The oracle state is guest state—not the host ARM64 process state:

- General registers required by the selected instruction subset (for 16-bit code, preserve full register values and architecturally visible high/low portions as defined by the model).
- Segment registers and resolved segment-base/addressing model: CS, DS, SS, and any used ES.
- IP and the precise instruction-boundary convention.
- Flags: CF, PF, AF, ZF, SF, TF, IF, DF, OF, with per-instruction modified/preserved/undefined behavior.
- Guest memory as a bounded address-space image with permissions and initial bytes.
- Guest stack bytes, SP, and stack region bounds.
- Any external call's explicit stub/oracle contract; never silently replace an unknown callee with a no-op.

Do not compare native ARM64 registers or host stack layout as if they were guest state.

## Comparison policy

For each in-domain case:

1. Initialize reference and translated executions from identical guest-state snapshots.
2. Execute to the same guest-visible stop condition (candidate return, defined trap, or documented stop point).
3. Capture guest-visible state before harness normalization.
4. Compare:
   - outcome class and return/continuation IP;
   - all architecturally observable registers;
   - each flag that is defined and observable by the contract;
   - guest memory writes, including exact address, width, and value;
   - guest stack/SP effects and any documented call effects.
5. Report undefined flags separately; do not assert equality for architecturally undefined results unless the original concrete behavior is intentionally modeled and documented.
6. Report first divergence with guest instruction address, expected/actual state field, and the source bytes/IR/native mapping.

No “ignore this mismatch” rule may be added after seeing a failing case without a documented semantic reason and a new review.

## Case coverage

The initial suite should include, only after preconditions are proved:

- Ordinary inputs exercising each reachable arithmetic/logical path.
- Both outcomes of each conditional branch, if both are supported by the established state contract.
- Boundary values for each operand width and carry/sign/zero/parity/auxiliary-carry behavior.
- Memory aliasing cases where the proven read/write ranges overlap.
- Stack and return-address integrity checks.
- Conditional-call cases using the verified callee contract; isolated stub tests must be labeled as such, not mistaken for whole-function equivalence.
- Unsupported or invalid states that must fail fast rather than execute approximate semantics.

Use deterministic seeds and preserve failing cases as minimized regression tests. Randomized/property testing supplements, but does not replace, hand-derived semantic cases.

## Independence / anti-circularity

- The reference behavior must not be generated from the candidate IR or backend.
- Golden decode must be independently checked from the hash-identified source bytes.
- Expected memory/register effects must not be copied from the translated implementation's own output.
- The same test vectors should be runnable against a second independent semantic implementation or a hand-calculated subset when feasible.
- Keep evidence, assumptions, and hypotheses in separate fields.

## Gate before writing the harness

The harness is blocked until the project has a documented, evidence-backed answer for:

- source bytes, instruction boundaries, and branch/call targets;
- guest load/segment/addressing model and relocation application;
- entry state, complete memory read/write set, and aliasing;
- flag semantics and observable state;
- external call contract or an explicitly restricted test domain that safely excludes it;
- function exit and stack behavior.

## Required report per run

Record machine-readable case IDs and summarize:

- total cases, passed, failed, unsupported/rejected;
- source/model/golden-decode/backend identities;
- per-case first divergence and full state diff;
- coverage of branches and instruction semantics;
- unresolved assumptions and limitations;
- reproducible command line and toolchain versions.

A passing narrow harness proves only the tested function/domain/model. It does not establish correctness of the whole executable, loader, runtime, or game.
