# LV1 Candidate A — flag checkpoints for ZF=1 vectors (review draft)

Status: **semantic review aid only; not a golden x86 trace and not implementation approval**.

This companion records arithmetic flag checkpoints for the synthetic disjoint-memory vectors in `LV1_CANDIDATE_A_ZF1_HAND_DERIVED_VECTORS_DRAFT.md`. It is intended to prevent a future test harness from comparing only final memory while missing incorrect flag lifting.

## Architectural rules in scope

For the 16-bit forms present in this path:

- `TEST r/m16, imm16`: result is AND for flags only; CF=0, OF=0; SF/ZF/PF reflect result; AF undefined.
- `OR r16, r/m16` and `XOR r16, r/m16`: CF=0, OF=0; SF/ZF/PF reflect result; AF undefined.
- `AND r16, r/m16`: CF=0, OF=0; SF/ZF/PF reflect result; AF undefined.
- `MOV` and near `RET` do not modify arithmetic flags.
- PF is even parity of the low 8 result bits; SF is bit 15; ZF is 1 iff the 16-bit result is zero.
- Undefined AF must be marked undefined in the reference/IR comparison policy, not assigned an invented expected value.

These checkpoints describe instruction-defined flags, not any undocumented DOS/runtime convention or CPU-specific behavior outside this instruction subset.

## Flag checkpoints for the hand-derived cases

Values are shown as `CF OF ZF SF PF`; AF is **U** (undefined) after TEST and each logical instruction. “TEST” is always the initial zero-word test at DS:86DA and selects the ZF=1 branch.

| Case | TEST result | TEST flags | OR result (AX) | OR flags | XOR result (AX) | XOR flags | AND result (AX) | AND flags |
|---|---:|---|---:|---|---:|---|---:|---|
| V1 | 0000 | 0 0 1 0 1 | 00F3 | 0 0 0 0 1 | 00A9 | 0 0 0 0 1 | 00A1 | 0 0 0 0 0 |
| V2 | 0000 | 0 0 1 0 1 | 0000 | 0 0 1 0 1 | FFFF | 0 0 0 1 1 | 0000 | 0 0 1 0 1 |
| V3 | 0000 | 0 0 1 0 1 | FFFF | 0 0 0 1 1 | FFFF | 0 0 0 1 1 | FFFF | 0 0 0 1 1 |
| V4 | 0000 | 0 0 1 0 1 | 8001 | 0 0 0 1 0 | FFFF | 0 0 0 1 1 | 8001 | 0 0 0 1 0 |

Correction note: the table's XOR/AND results must be interpreted with each case's initial `03BA` and the freshly stored `03B6`; it is a checkpoint table, not a substitute for the full memory-state vector.

## Branch and preservation checks

- Immediately after TEST, ZF=1 in every listed case; JZ at load `0x235B` is taken to `0x2363`.
- OR, XOR, and AND replace the arithmetic flags according to their result; later MOV instructions and RET preserve the flags left by AND.
- A future oracle should compare defined CF/OF/ZF/SF/PF at the candidate's return point, while carrying AF as undefined. It should also record other preserved flags under the validated CPU model.
- The branch result must be derived from memory at DS:86DA, not supplied as an independent initial ZF bit.

## Review caveat

These values are hand-calculated from the documented instruction sequence and vector operands. They have not been executed against the original binary or an independent x86 emulator. Independent review should recompute parity and result flags, then validate them against a trusted instruction-semantics reference before they become test expectations.

**Candidate A remains blocked for lifter/IR/codegen.**
