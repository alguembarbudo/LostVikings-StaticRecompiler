# LV1 Candidate A — validation gate (provisional)

Status: **candidate only; not approved for lifting or code generation**.

This document records the current narrow PoC candidate and the unresolved preconditions. It is not a substitute for the byte-level audit report and does not assert a runtime ABI that has not been demonstrated.

## Binary identity / coordinate systems

- Executable: `VIKINGS.EXE` (DOS MZ), SHA-256 `7EB81EC3C39BD96145671EC8616D48FBBC27C779485B61936DB38F962F79B21B`.
- MZ header: `0x200` bytes.
- Candidate file range: `0x02552..0x0257E` inclusive (**45 bytes**).
- Candidate load-module range: `0x2352..0x237E` inclusive.
- Keep file offsets, load-module offsets, and runtime physical/linear addresses distinct. The mapping above only subtracts the parsed MZ header size; it does **not** establish the runtime segment base or DS.

## Boundary evidence recorded so far

- A near `CALL rel16` xref at file offset `0x0021E` targets load-module offset `0x2352`.
- The candidate's decoded path contains an internal conditional branch and ends in `RET`.
- The proposed range is bounded by the entry xref, the decoded internal branch/path, the return, and following bytes—not by a heuristic “scan until RET” alone.
- Decode review counted **14 instructions** (corrected from an earlier 13-instruction note).

## Provisional instruction-level summary

The current audit notes describe this sequence; exact byte/opcode evidence must remain attached to the source audit before this is treated as a golden decode:

1. `MOV AX, 0`
2. `TEST word [0x86DA], 0xFFFF`
3. `JZ +6`
4. Conditional `CALL 0x2EF8`
5. `MOV AX, [0x86DC]`
6. `OR AX, [0x86DE]`
7. `MOV [0x03B6], AX`
8. `MOV AX, [0x03B6]`
9. `XOR AX, [0x03BA]`
10. `AND AX, [0x03B6]`
11. `MOV [0x03B8], AX`
12. `MOV AX, [0x03B6]`
13. `MOV [0x03BA], AX`
14. `RET`

This summary is **not** yet a complete machine-readable decode golden: instruction start offsets, exact bytes, prefix/operand-size facts, branch target arithmetic, and final boundary proof must be recorded from the executable.

## Gate blockers

Before implementation, independently establish and document:

- [ ] Full exact byte slice and per-instruction file offset, bytes, length, mnemonic, operands.
- [ ] Relative branch and call target calculations, including source IP convention and mapped target offsets.
- [ ] Runtime model for CS, DS, SS, IP, stack, and MZ relocation application; specifically resolve whether absolute memory operands are DS-relative and what DS points to.
- [ ] Initial-state contract for AX and every memory location read or written; no guessed symbolic names.
- [ ] Complete read/write set and aliasing analysis for `0x86DA`, `0x86DC`, `0x86DE`, `0x03B6`, `0x03B8`, `0x03BA` and any callee effects.
- [ ] Exact flag semantics and observability for `TEST`, `JZ`, `OR`, `XOR`, `AND`, and the conditional call; define preserved/undefined flags explicitly.
- [ ] Call contract for `0x2EF8`: entry state, return state, stack effect, memory/flag side effects, and whether the candidate test can safely constrain the path to skip it.
- [ ] Independent decode/boundary review against the same hash-identified file.
- [ ] Differential oracle contract: input guest state, bounded memory image, execution result, and comparison of all observable registers/flags/memory/stack effects.
- [ ] Define supported input domain and fail-fast behavior outside it; no silently approximated behavior.

## Acceptance rule

Candidate A stays **blocked** until all blockers are resolved with byte-addressable evidence and the oracle can be stated independently of the proposed IR/backend. Passing this gate authorizes only a narrowly scoped decode/IR experiment—not a full-game recompilation claim.

No original executable, `.DAT`, game asset, generated native binary, or machine-specific path should be committed to this repository.
