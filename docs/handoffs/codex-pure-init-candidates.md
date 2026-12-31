# Handoff ? Pure init candidates C-K

## Scope
- Added pure init/store+RET candidates with no branch/call/port/INT:
  - C `0x2C12..0x2CA2` (24 word stores + RET)
  - D `0x11DF..0x1203` (6 byte stores + 1 word store + RET)
  - E `0x2D07..0x2D2B` (6 word stores + RET)
  - F `0x200A..0x201C` (3 word stores + RET)
  - G `0x1559..0x1568` (MOV [disp16],AX + 2 word stores + RET)
  - H `0x154A..0x1568` (3 mem copies via AX + 2 word stores + RET)
  - I `0x67E0..0x67FE` (imm store + 4 mem copies via AX + RET)
  - J `0x1B98..0x1BA4` (2 mem copies via AX + RET)
  - K `0x2DB7..0x2DC3` (mem copy via AX + imm word store + RET)
- Added generic decode/lower helpers for byte/offset-defined candidates.
- Wired CLI `--candidate-c..g`, Rust tests, C differential (`PURE_INIT_PASS`), AArch64 object compiles.

## Files
- `crates/lv1-static-recomp/src/lib.rs`
- `crates/lv1-static-recomp/src/main.rs`
- `crates/lv1-static-recomp/tests/candidate_pure_init.rs`
- `tests/differential/test_candidate_pure_init.c`
- `scripts/build_and_test.ps1`
- `docs/STATUS.md`, `docs/TASK_BOARD.md`

## Validation
- `cargo test` green (includes 9 pure-init tests).
- `scripts/build_and_test.ps1` with real `LV1_EXE` (read-only): ALL TESTS PASS, CANDIDATE_B_PASS, PURE_INIT_PASS, GUEST_RUNTIME_TESTS_PASS, GUEST_IO_TESTS_PASS, AARCH64_OBJECTS_OK, GOLDEN_DECODE_PASS, MZ_MAP_PASS, DS_INIT_AUDIT_PASS, PORT201_CONTRACT_PASS (exit 0).

## Limits
- Pure store slices only; no control-flow/IO/IRQ unlocked.
- No main changes; no original exe/assets modified.
