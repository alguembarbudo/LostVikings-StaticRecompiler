# LV1 Candidate A — same-segment operand range and alias review

Status: **conditional static reasoning; not a runtime memory-map proof or implementation approval**.

This note sharpens the aliasing question for the documented 16-bit Candidate A path. It uses only effective offsets present in the decoded instructions. It does not assume a flat host address or resolve the DOS loader's DS base.

## DS-relative word ranges

Under ordinary 16-bit x86 addressing for a word operand at offset `o`, the two byte offsets are `o` and `o+1`. All offsets listed here are below `0xFFFF`, so none wraps the 16-bit offset boundary.

| Operand | Segment:offset | Byte-offset interval |
|---|---|---|
| TEST source | DS:86DA | 86DA–86DB |
| conditional-path OR source | DS:86DE | 86DE–86DF |
| first store / reload / AND source / final reload | DS:03B6 | 03B6–03B7 |
| result store | DS:03B8 | 03B8–03B9 |
| XOR source / final store | DS:03BA | 03BA–03BB |

## Conditional non-overlap conclusion

If all these operands use the same DS selector/base and the conventional 16-bit effective-offset interpretation, the intervals above are pairwise disjoint. In particular:

- `DS:86DA`, `DS:86DE` are separated by two untouched bytes (`86DC–86DD`).
- `DS:03B6`, `DS:03B8`, `DS:03BA` are consecutive two-byte slots and do not overlap.
- The `0x86xx` and `0x03xx` groups are far apart in the same segment's offset space.

Therefore, for that restricted address model, the path's DS-relative operands do not alias each other. The repeated accesses to DS:03B6 and DS:03BA are intentional same-location read/write sequencing, not cross-operand overlap.

## What this does not prove

- DS's runtime selector, base, limit, or whether the original program's actual execution model matches the assumed 16-bit addressing.
- Physical/linear aliasing between DS memory and SS stack memory. A near RET reads through SS:SP; the stack region could overlap data through segment-base relationships not yet established.
- Whether interrupts, callbacks, DMA/device effects, or external calls mutate the listed memory during execution. The selected ZF=1 path skips the candidate's CALL, but this is not a global execution-environment proof.
- Whether initial memory is readable/writable or whether writes have other guest-visible effects.
- The ZF=0 path or callee `0x2EF8`.

## Required next evidence

To upgrade this note from conditional reasoning to a test-harness assumption, independently document the guest segment/address model, DS/SS values and bases, segment limits/permissions, stack placement, and whether asynchronous or external mutation is in scope. Preserve symbolic segment:offset operands until those facts are established.

**Candidate A remains blocked for decoder/lifter/IR/codegen.** This note narrows one proof obligation but does not discharge the loader, calling-convention, oracle, or runtime-state gates.
