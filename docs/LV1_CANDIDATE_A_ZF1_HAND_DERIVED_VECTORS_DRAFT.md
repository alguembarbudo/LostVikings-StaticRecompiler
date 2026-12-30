# LV1 Candidate A — hand-derived ZF=1 semantic vectors (draft)

Status: **review aid only; not an executable oracle and not implementation approval**.

These vectors exercise the already documented Candidate A ZF=1 branch under an explicitly synthetic, flat-independent symbolic memory model. They do not establish that the initial states occur in the original game, resolve DS, prove the calling convention, or validate an x86 reference engine. Their purpose is to give an independent reviewer arithmetic checkpoints before a future harness is written.

## Preconditions shared by all vectors

- Source identity and byte range: use the hash/range recorded in `VALIDATION_GATE_LV1_CANDIDATE_A.md`; do not use a different binary silently.
- Candidate entry is load IP `0x2352`; the branch at `0x235B` is taken only because the 16-bit word read at symbolic `DS:0x86DA` is `0x0000`.
- The vectors deliberately restrict the path to ZF=1, so the CALL at `0x235D` and read at `DS:0x86DC` are skipped. This is a test-domain restriction, not an observed invariant.
- All listed words are little-endian 16-bit values. For the simple vectors below, the DS-relative word ranges `86DA`, `86DE`, `03B6`, `03B8`, and `03BA` are assumed non-overlapping after the eventual address mapping is established. Until then, treat them as symbolic locations, not flat addresses.
- A valid guest near-return word exists at `SS:SP`; expected continuation IP is named per case. The oracle must model guest `RET`, not host return.

## Sequencing to check

With entry AX overwritten to zero and `DS:86DA = 0`:

1. `AX := 0 OR word[DS:86DE]`; then `word[DS:03B6] := AX`.
2. Reload AX from `DS:03B6`.
3. `AX := AX XOR word[DS:03BA]`.
4. `AX := AX AND word[DS:03B6]`.
5. `word[DS:03B8] := AX`.
6. Reload AX from `DS:03B6`; `word[DS:03BA] := AX`.
7. Guest near RET consumes the return IP from `SS:SP` and advances SP by 2.

Do not collapse this into a single expression until aliasing is proven absent: each read observes memory after earlier stores.

## Synthetic disjoint-memory vectors

Notation: initial words are shown before execution. All unspecified memory is unchanged. Initial `DS:03B6`, `DS:03B8`, and `DS:03BA` are distinct; `DS:86DA` and `DS:86DE` do not alias them. `SP=S`, stack word `[SS:S]=RET_IP`.

| Case | 86DA | 86DE | 03BA (initial) | Expected 03B6 | Expected 03B8 | Expected 03BA (final AX) | Expected final AX |
|---|---:|---:|---:|---:|---:|---:|---:|
| V1 | 0000 | 00F3 | 005A | 00F3 | 00A1 | 00F3 | 00F3 |
| V2 | 0000 | 0000 | FFFF | 0000 | 0000 | 0000 | 0000 |
| V3 | 0000 | FFFF | 0000 | FFFF | 0000 | FFFF | FFFF |
| V4 | 0000 | 8001 | 7FFE | 8001 | 0000 | 8001 | 8001 |

### Hand-check for V1

- First store: AX starts at `0000`; OR `00F3` gives `00F3`; `03B6 := 00F3`.
- Reload and XOR: `00F3 XOR 005A = 00A9`.
- AND: `00A9 AND 00F3 = 00A1`; therefore `03B8 := 00A1`.
- Final reload: AX=`00F3`; `03BA := 00F3`.
- Final AND flags (for result `00A1`): CF=0, OF=0, ZF=0, SF=0, PF=0 (low byte `A1` has odd parity); AF is undefined. Note these are flags immediately after the AND, before later MOVs, which do not alter flags.

## What a future harness must add

These arithmetic vectors are not sufficient for equivalence. The executable harness must separately cover:
- exact guest segment/address mapping and word access boundaries;
- input and output register/flag snapshots, including preserved flags and undefined AF policy;
- stack bytes, SP, return IP, and guest RET behavior;
- aliasing cases only after address mapping is known, including overlaps between each read/write word;
- the ZF=0 path only after the external callee `0x2EF8` is audited or modeled by a reviewed, explicitly scoped contract;
- independent x86 reference execution and per-case reproducible first-divergence reports.

## Gate status

**Candidate A remains blocked for decoder/lifter/IR/codegen.** These hand-derived examples are review checkpoints only. A mismatch would falsify a future implementation or expose a mistaken vector; a match would not by itself prove semantic equivalence to the original executable.
