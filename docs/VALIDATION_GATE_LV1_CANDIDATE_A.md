# LV1 Candidate A ? validation gate (provisional)

Status: **candidate only; not approved for lifting or code generation**.

This document records the current narrow PoC candidate and the unresolved preconditions. It is not a substitute for the byte-level audit report and does not assert a runtime ABI that has not been demonstrated.

## Binary identity / coordinate systems

- Executable: `VIKINGS.EXE` (DOS MZ), SHA-256 `7EB81EC3C39BD96145671EC8616D48FBBC27C779485B61936DB38F962F79B21B`.
- MZ header: `0x200` bytes.
- Candidate file range: `0x02552..0x0257E` inclusive (**45 bytes**).
- Candidate load-module range: `0x2352..0x237E` inclusive.
- Keep file offsets, load-module offsets, and runtime physical/linear addresses distinct. The mapping above only subtracts the parsed MZ header size; it does **not** establish the runtime segment base or DS.

## Boundary evidence recorded so far (facts)

- Static xref scan (E8/E9 rel16 over load module) found **7 xrefs to load `0x2352`**:
  - load `0x001E` (file `0x0021E`): `CALL rel16` disp=+0x2331 -> `0x2352` (entry-chain call)
  - load `0x0169` (file `0x00369`): `CALL rel16` -> `0x2352`
  - load `0x0191` (file `0x00391`): `JMP rel16` -> `0x2352` (tail/jump entry)
  - load `0x04E3` (file `0x006E3`): `CALL rel16` -> `0x2352`
  - load `0x04F1` (file `0x006F1`): `CALL rel16` -> `0x2352`
  - load `0x089D` (file `0x00A9D`): `CALL rel16` -> `0x2352`
  - load `0x1C1F` (file `0x01E1F`): `CALL rel16` -> `0x2352`
- No external Jcc/JMP/CALL rel16 entry was found into the middle `0x2353..0x237E` (static scan).
- The candidate ends with `C3` (`RET near`) at load `0x237E` (file `0x0257E`).
- The previous byte `0x2351` is `C3` (end of preceding block) and the next byte `0x237F` begins a different sequence (`B9 00 01 E2 FE ...`).
- The proposed range is supported by xrefs + internal control flow + return/boundary bytes ? not by a heuristic "scan until RET" alone.

## Provisional instruction-level summary (byte-validated locally; still not a golden artifact)

The 14 instructions below were manually decoded and checked against the raw bytes (local validation report, 2026-12-30). This remains **not** a machine-readable decode golden committed as authoritative until independently reviewed and attached with full per-instruction evidence format.

| # | load | file | bytes | decode |
|---:|---:|---:|---|---|
| 1 | 0x2352 | 0x02552 | B8 00 00 | MOV AX,0x0000 |
| 2 | 0x2355 | 0x02555 | F7 06 DA 86 FF FF | TEST word ptr [0x86DA],0xFFFF |
| 3 | 0x235B | 0x0255B | 74 06 | JZ +6 -> 0x2363 |
| 4 | 0x235D | 0x0255D | E8 98 0B | CALL rel16 disp=0x0B98 -> 0x2EF8 (file 0x030F8) |
| 5 | 0x2360 | 0x02560 | A1 DC 86 | MOV AX,[0x86DC] |
| 6 | 0x2363 | 0x02563 | 0B 06 DE 86 | OR AX,word ptr [0x86DE] |
| 7 | 0x2367 | 0x02567 | A3 B6 03 | MOV word ptr [0x03B6],AX |
| 8 | 0x236A | 0x0256A | A1 B6 03 | MOV AX,word ptr [0x03B6] |
| 9 | 0x236D | 0x0256D | 33 06 BA 03 | XOR AX,word ptr [0x03BA] |
| 10 | 0x2371 | 0x02571 | 23 06 B6 03 | AND AX,word ptr [0x03B6] |
| 11 | 0x2375 | 0x02575 | A3 B8 03 | MOV word ptr [0x03B8],AX |
| 12 | 0x2378 | 0x02578 | A1 B6 03 | MOV AX,word ptr [0x03B6] |
| 13 | 0x237B | 0x0257B | A3 BA 03 | MOV word ptr [0x03BA],AX |
| 14 | 0x237E | 0x0257E | C3 | RET near |

Control-flow facts:
- ZF==1 path: 1-2-3(jump)-6..14 (skips CALL 0x2EF8 and MOV AX,[0x86DC]).
- ZF==0 path: 1-2-3(fallthrough)-4-5-6..14.

## Known partial evidence about callee `0x2EF8` (not audited)
- First bytes observed at load `0x2EF8`: `C7 06 DC 86 00 00 F7 06 DA 86 FF FF 74 64 ...` (MOV word ptr [0x86DC],0; TEST word ptr [0x86DA],0xFFFF; JZ ...).
- `IN AL,DX` appears later in that callee region (IO access indicated) ? **observed as byte pattern presence only; full semantics/side effects not audited**.
- Therefore the ZF==1 path avoids the CALL but does **not** remove the need to prove initial memory/DS/flag state and observable contract.

## Gate blockers

Before implementation, independently establish and document:

- [ ] Independent golden decode review against the same hash-identified file (confirm the 14-instruction table above).
- [ ] Runtime model for CS, DS, SS, IP, stack, and MZ relocation application; specifically resolve whether absolute memory operands are DS-relative and what DS points to.
- [ ] Initial-state contract for AX and every memory location read or written; no guessed symbolic names.
- [ ] Complete read/write set and aliasing analysis for `0x86DA`, `0x86DC`, `0x86DE`, `0x03B6`, `0x03B8`, `0x03BA` and any callee effects.
- [ ] Exact flag semantics and observability for `TEST`, `JZ`, `OR`, `XOR`, `AND`, and the conditional call; define preserved/undefined flags explicitly (CF/OF cleared by TEST/OR/XOR/AND; AF undefined on x86; ZF/SF/PF defined).
- [ ] Call contract for `0x2EF8`: entry state, return state, stack effect, memory/flag/IO side effects, and whether the candidate test can safely constrain the path to skip it.
- [ ] Differential oracle contract: input guest state, bounded memory image, execution result, and comparison of all observable registers/flags/memory/stack effects.
- [ ] Define supported input domain and fail-fast behavior outside it; no silently approximated behavior.

## Acceptance rule

Candidate A stays **blocked** until all blockers are resolved with byte-addressable evidence and the oracle can be stated independently of the proposed IR/backend. Passing this gate authorizes only a narrowly scoped decode/IR experiment ? not a full-game recompilation claim.

No original executable, `.DAT`, game asset, generated native binary, or machine-specific path should be committed to this repository.
