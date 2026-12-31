# Handoff ? AL/AH + IN/OUT (porta 0x201) scripted

## Scope
- Added 8-bit AL/AH support in decoder/IR/codegen C/AArch64: MOV r8,r8, TEST AL/imm8, TEST r8/imm8, TEST r8/r8, AND AL,imm8, XOR r8,imm8, NOT r8.
- Added IN AL,DX / OUT DX,AL in decoder/IR/codegen C wired to `guest_io_in8/out8` (fail-closed). AArch64 asm emitter emits explicit fail-fast for IN/OUT (C path is validated).
- Added `GuestIoState* io` (optional, NULL = no I/O) to end of `GuestState` (offsets preserved). Named `struct GuestIoState` in guest_io.h for forward-decl compatibility.
- New differential test `tests/differential/test_candidate_io.c` (IO_PASS).

## Validation
- `cargo test` green.
- `scripts/build_and_test.ps1` with real LV1_EXE (read-only): ALL TESTS PASS, CANDIDATE_B_PASS, PURE_INIT_PASS (C-K), FLAGS_PASS, REGS_PASS, IO_PASS, GUEST_RUNTIME_TESTS_PASS, GUEST_IO_TESTS_PASS, AARCH64_OBJECTS_OK, GOLDEN_DECODE_PASS, MZ_MAP_PASS, DS_INIT_AUDIT_PASS, PORT201_CONTRACT_PASS (exit 0).

## Limits
- IN/OUT only scripted (no RC timing/cycles/PIC/IRQ delivery). 
- AArch64 asm emitter does not execute IN/OUT (explicit fail-fast); C path validated.
- CALL 0x2EF8 still blocked.
- 0x79FB not fully lifted yet (needs Jcc/JCXZ/LOOPE, 8-bit reg coverage beyond AL/AH, mem/reg forms used there, etc.).
