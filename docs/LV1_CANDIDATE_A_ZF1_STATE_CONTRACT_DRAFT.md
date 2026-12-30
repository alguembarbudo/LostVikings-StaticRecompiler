# LV1 Candidate A — ZF=1 narrow-state contract (draft)

Status: **documentation-only draft; not an implementation authorization**.

This contract describes the architectural state needed to reason about the statically decoded ZF=1 path of Candidate A. It does not establish the DOS loader's runtime segment bases, prove that this state occurs during the game, or authorize lifting/IR/codegen. The byte-identical executable identity and candidate evidence are recorded in the validation gate and xref/decode review.

## Scope and selected path

Candidate A is load-module `0x2352..0x237E` (file `0x02552..0x0257E`, 45 bytes). At `0x235B`, `JZ +6` targets `0x2363`. The selected path is:

1. `MOV AX,0` at `0x2352`.
2. `TEST word ptr [0x86DA],0xFFFF` at `0x2355`.
3. `JZ 0x2363` at `0x235B`, taken.
4. Skip the `CALL 0x2EF8` at `0x235D` and `MOV AX,[0x86DC]` at `0x2360`.
5. Execute instructions at `0x2363..0x237E`, ending with `RET near`.

The branch predicate is not an independent input flag: `TEST` sets ZF from the memory operand. With the 16-bit mask `0xFFFF`, ZF=1 iff the 16-bit value read at the effective address is zero. Thus the proposed path precondition is a zero word at the resolved guest address for DS: `0x86DA`, not an arbitrary seeded ZF=1.

## Required input snapshot

A test case must specify the complete guest state needed to execute the path, not just symbolic inputs:

- CPU/mode and 16-bit instruction semantics.
- CS, DS, SS, and the validated segment-to-linear/physical address mapping. Until the DOS/MZ load model is established, DS-relative addresses remain symbolic `DS:disp16`; do not substitute guessed flat addresses.
- IP = candidate entry `0x2352` under the selected, explicitly documented code-segment convention.
- All registers at entry. AX is overwritten with zero before use on this path; other registers are not written by the listed path but must be captured if observable by the harness/calling convention.
- Initial flags and definedness. `TEST` determines CF/OF=0, ZF/SF/PF from the result, and AF is undefined; branch decision uses the resulting ZF. DF/IF/TF and other unaffected bits must be modeled as preserved if they are in the selected CPU contract.
- Bounded readable/writable guest memory, including initial bytes at each referenced DS-relative word and any aliases.
- SS:SP, stack bytes, permissions/bounds, and a valid 16-bit near return address. The RET reads the return IP from the guest stack and advances SP by two; do not model it as a host return.
- Stop condition and allowed continuation target for the guest RET.

## Path memory accesses (effective offsets; DS base still unresolved)

| Instruction | Access | Required observation |
|---|---|---|
| `TEST [0x86DA],FFFF` | Read 16 bits at DS:86DA | Must read zero for selected path |
| `OR AX,[0x86DE]` | Read 16 bits at DS:86DE | Input to AX and flags |
| `MOV [0x03B6],AX` | Write 16 bits at DS:03B6 | First path store |
| `MOV AX,[0x03B6]` | Read 16 bits at DS:03B6 | May alias prior/other locations |
| `XOR AX,[0x03BA]` | Read 16 bits at DS:03BA | Input to XOR |
| `AND AX,[0x03B6]` | Read 16 bits at DS:03B6 | Input to AND |
| `MOV [0x03B8],AX` | Write 16 bits at DS:03B8 | Result store |
| `MOV AX,[0x03B6]` | Read 16 bits at DS:03B6 | Final AX source |
| `MOV [0x03BA],AX` | Write 16 bits at DS:03BA | Final store |
| `RET` | Read 16 bits at SS:SP | Guest continuation IP; SP += 2 |

This table is an instruction-derived access list, not proof that the referenced addresses are distinct, mapped, or valid in the original program. Alias analysis must use the resolved guest address model and byte ranges.

## Derived symbolic behavior (only if memory mapping and execution model are supplied)

Let the initial word at DS:86DA be zero, and let M denote guest memory under the established DS mapping. The first store writes `M[03B6] := M[03DE]` because AX is zeroed and ORed with the word at DS:86DE. Later instructions compute:

- `T := M[03B6] XOR M[03BA]`
- `R := T AND M[03B6]`
- `M[03B8] := R`
- `AX := M[03B6]`
- `M[03BA] := AX`

These expressions are sequencing-sensitive: values must be read after prior stores, and overlapping words/addresses must be modeled exactly. They are not a substitute for a byte-accurate reference execution.

## Observable result and oracle requirements

Capture and compare, before any harness normalization:

- Guest outcome and RET continuation IP.
- Guest SP before/after, and the exact stack read.
- AX and every other architecturally observable register.
- Defined flags after the final `AND`; report AF as undefined rather than asserting a value.
- Exact guest memory writes (address, width, value, order where relevant), plus unchanged memory if the oracle claims preservation.
- Any exception or unsupported state, with fail-fast behavior.

The reference oracle must be independent of the future IR/backend. A hand-derived formula alone is insufficient until its memory aliasing, flag, and stack semantics are checked against an independent x86-16 semantic implementation or independently reviewed reference trace.

## Explicit blockers

- [ ] Establish loader/runtime segment model and DS value/base; retain symbolic DS-relative addresses until proven.
- [ ] Establish function calling convention and whether the 7 confirmed direct xrefs share compatible entry state and return contract.
- [ ] Prove or clearly label the selected zero-word precondition as a synthetic test-domain restriction, not an observed game-state invariant.
- [ ] Complete byte-range alias analysis for all memory operands/stores under the resolved address model.
- [ ] Independently validate 16-bit near RET, flags definedness, and state comparison policy.
- [ ] Define a reproducible independent reference oracle and case set.
- [ ] Decide whether this isolated path is useful as a PoC target without overstating coverage of the original executable.

## Gate status

**Candidate A remains blocked for lifter/IR/codegen.** This draft only makes the narrow ZF=1 path's required guest-state inputs and observable effects explicit. Passing these documentation items would authorize review of a harness design—not automatically implementation or a claim of equivalence.
