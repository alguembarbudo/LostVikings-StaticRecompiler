# LV1 Candidate A input/output contract (ZF==1 path)

Status: **narrow harness contract for the ZF==1 path only**. The ZF==0 path calls the unresolved callee `0x2EF8` and stays fail-fast (see `docs/CALLEE_CONTRACT_LV1_0x2EF8.md`).

## Scope

- Source: `VIKINGS.EXE`, SHA-256 `7EB81EC3C39BD96145671EC8616D48FBBC27C779485B61936DB38F962F79B21B`.
- Candidate range: load `0x2352..0x237E` (14 instructions; see `docs/VALIDATION_GATE_LV1_CANDIDATE_A.md`).
- Entry: `IP = 0x2352`, `DS`/`SS` arbitrary 16-bit segment values, bounded guest memory image of at least `GUEST_MEM_MIN_SIZE` (1 MiB) with 20-bit physical wrap.
- Supported domain: `word [DS:0x86DA] == 0`, so the `TEST` at `0x2355` sets `ZF=1` and the `JZ` at `0x235B` skips `CALL 0x2EF8` and `MOV AX,[0x86DC]`.
- Out of domain: `word [DS:0x86DA] != 0` reaches the unresolved `CALL` at `0x235D`; generated code stops with `halted=1`, `error_code=1`, `ip=0x235D` (fail-fast, no fake callee semantics).

## Entry state

| State | Required on entry? | Notes |
|---|---|---|
| `AX` | No | Overwritten by `MOV AX,0x0000` at `0x2352`; caller value must not affect the result. |
| `BX, CX, DX, SI, DI, BP` | No | Not read or written by this path; must be preserved on exit. |
| `CS, ES` | No | Not used by this path; preserved. |
| `DS` | Yes | Base for all absolute memory operands (`DS:offset`), 20-bit physical wrap. |
| `SS`, `SP` | Yes | `RET near` at `0x237E` reads the near return IP from `SS:SP` and increments `SP` by 2 (16-bit wrap). |
| Flags (`ZF/SF/PF/CF/OF/AF`) | No | Initial flags are not read; `TEST`/`OR`/`XOR`/`AND` overwrite the architecturally defined flags. |
| Memory | Yes | At least `DS:0x86DA`, `DS:0x86DE`, `DS:0x03B6`, `DS:0x03BA`, and the stack word `SS:SP` must be readable; writes go to `DS:0x03B6..0x03BB`. |

## Read/write set (ZF==1 execution)

| Instruction | Load offset | Segment:offset | Width | Operation |
|---|---:|---|---:|---|
| `TEST word [86DA],0xFFFF` | `0x2355` | `DS:86DA` | 16 | read |
| `OR AX, word [86DE]` | `0x2363` | `DS:86DE` | 16 | read |
| `MOV word [03B6], AX` | `0x2367` | `DS:03B6` | 16 | write |
| `MOV AX, word [03B6]` | `0x236A` | `DS:03B6` | 16 | read |
| `XOR AX, word [03BA]` | `0x236D` | `DS:03BA` | 16 | read |
| `AND AX, word [03B6]` | `0x2371` | `DS:03B6` | 16 | read |
| `MOV word [03B8], AX` | `0x2375` | `DS:03B8` | 16 | write |
| `MOV AX, word [03B6]` | `0x2378` | `DS:03B6` | 16 | read |
| `MOV word [03BA], AX` | `0x237B` | `DS:03BA` | 16 | write |
| `RET near` | `0x237E` | `SS:SP` | 16 | read (return IP), `SP += 2` |

- Read set: `{DS:0x86DA, DS:0x86DE, DS:0x03B6, DS:0x03BA, SS:SP}` (`0x86DC` is **not** read on ZF==1).
- Write set: `{DS:0x03B6, DS:0x03B8, DS:0x03BA}`, i.e. exactly the six bytes `DS:0x03B6..0x03BB` (little-endian 16-bit writes).
- `DS:0x86DC` is not read or written on the ZF==1 path; its input value is irrelevant and must remain unchanged.
- `RET` does not write the stack word; it only reads it and advances `SP`.

## Aliasing analysis

- The logical word ranges `0x86DA..0x86DB`, `0x86DC..0x86DD`, `0x86DE..0x86DF`, `0x03B6..0x03B7`, `0x03B8..0x03B9`, `0x03BA..0x03BB` are disjoint within a 16-bit segment.
- Physical addresses use `((seg << 4) + offset) & 0xFFFFF` (20-bit bus wrap) with per-byte 16-bit offset wrap. Because the offsets above are distinct and not `0xFFFF`, the accesses above do not alias each other for any 16-bit `DS`; the stack read uses a separate `SS:SP` address and may alias `DS` memory only if the caller chooses overlapping physical addresses.
- Multi-byte accesses are little-endian; byte 2 of a word uses `offset.wrapping_add(1)` (wraps to `0x0000` at `0xFFFF`); none of the candidate word operands sits at `0xFFFF`.

## Flag semantics

Logical instructions `TEST`, `OR`, `XOR`, `AND` on this path:

- `ZF = (result == 0)`, `SF = bit15(result)`, `PF = parity(low byte of result)`.
- `CF = 0`, `OF = 0`.
- `AF` is architecturally undefined; the runtime records `af_defined = 0` and leaves `af` untouched. Tests must not compare `af` unless `af_defined == 1`.
- The final observable flags are those of the last flag-setting instruction on the path (`AND AX,[03B6]` at `0x2371`), because `MOV`, `JZ`, and `RET` do not modify flags.

## Exit state

- `halted = 1`, `error_code = 0`.
- `ip` = word popped from `SS:SP` (the caller's return address).
- `sp` = initial `SP + 2` modulo 16 bits.
- `ax` = result of the AND at `0x2371` (same value as `[DS:0x03B6]`).
- `[DS:0x03B6]` = `[DS:0x86DE]` (since `AX=0` at entry; `OR` result), `[DS:0x03B8]` = `AX & [DS:0x03B6]`, `[DS:0x03BA]` = final `AX`.
- `BX, CX, DX, SI, DI, BP, CS, DS, ES, SS` unchanged.

## Fault behavior outside the supported domain

- `s == NULL`, `mem == NULL`, or `mem_len < 1 MiB` -> `halted=1`, `error_code=2`.
- Any guest byte access whose 20-bit physical address `>= mem_len` -> `halted=1`, `error_code=2`.
- `[DS:0x86DA] != 0` -> `halted=1`, `error_code=1`, `ip=0x235D` (blocked call).
- No other fault is defined by this contract.

## Verification coverage

- Rust `candidate_a_ir_memory_access_set_matches_contract` asserts the read/write address sets over the full lowered IR (reads include `0x86DC` from the ZF==0-only `MOV AX,[0x86DC]`; writes are exactly `0x03B6`, `0x03B8`, `0x03BA`).
- C harness `tests/differential/test_candidate_a.c::test_entry_state_and_exact_write_set` proves:
  - garbage initial `AX`, flags, and unused registers do not influence results and are preserved/overwritten as specified;
  - `af_defined` is cleared;
  - `DS:0x86DC`, `DS:0x86DA`, `DS:0x86DE`, and the stack return word are unchanged on ZF==1;
  - a full 1 MiB before/after scan shows exactly six changed bytes, all inside `DS:0x03B6..0x03BB` (exact write set, no aliasing surprises).
- Existing two-segment case (`DS=0x1000`, `SS=0x2000`) remains in `case5_segmented_ds_ss`.

## Remaining gate blockers (not claimed closed here)

- Independent golden decode review of the 14 instructions.
- MZ relocation/segment-loading model beyond this bounded-image contract.
- Callee `0x2EF8` contract (hardware port `0x201` I/O, `CLI/STI`, timing) — documented as unresolved.
- Full differential oracle report and randomized/boundary coverage across the wider supported domain.
