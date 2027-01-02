# Handoff ? Candidate B (init-globals 0x2CA3) + MOV mem,imm8/16

## Scope (this slice)
- Add static support for `MOV word/byte ptr [disp16], imm16/imm8` (C6 /0, C7 /0, modrm=06) in decoder/IR/C codegen/AArch64 codegen.
- Add Candidate B: `0x2CA3..0x2CE3` (12 stores + RET), pure DS init stores, no branch/call/port.
- Add differential C test proving exact write set (20 bytes), AX/flags preservation, RET SS:SP, non-zero DS/SS.
- Wire candidate B into CLI (`--candidate-b`), build script generation + host diff + AArch64 object compile.

## Files changed/added
- `crates/lv1-static-recomp/src/decoder.rs` ? C6/C7 imm store decode.
- `crates/lv1-static-recomp/src/ir.rs` ? `StoreImm16`/`StoreImm8`.
- `crates/lv1-static-recomp/src/codegen_c.rs` ? imm store emit; avoid unused end label.
- `crates/lv1-static-recomp/src/codegen_aarch64.rs` ? imm store emit; avoid unused end label.
- `crates/lv1-static-recomp/src/lib.rs` ? Candidate B bytes/decode/lower.
- `crates/lv1-static-recomp/src/main.rs` ? `--candidate-b` CLI.
- `crates/lv1-static-recomp/tests/candidate_a.rs` ? evaluator/mem-set handle new ops.
- `crates/lv1-static-recomp/tests/candidate_b.rs` ? decode/lower/codegen tests.
- `tests/differential/test_candidate_b.c` ? host differential/reference test.
- `scripts/build_and_test.ps1` ? generate/compile/run candidate B.
- `docs/STATUS.md` ? status update.

## Validation (local)
- `cargo test` ? 14/14 candidate_a + 4/4 candidate_b pass.
- `scripts/build_and_test.ps1` with `LV1_EXE=C:\Games\Lost Vikings 1\VIKINGS.EXE` (real exe, read-only): `ALL TESTS PASS`, `CANDIDATE_B_PASS`, `GUEST_RUNTIME_TESTS_PASS`, `GUEST_IO_TESTS_PASS`, `AARCH64_OBJECTS_OK`, `GOLDEN_DECODE_PASS`, `MZ_MAP_PASS`, `DS_INIT_AUDIT_PASS`, `PORT201_CONTRACT_PASS` (exit 0).

## Not done / honest limits
- No new I/O/IRQ/port semantics; no CALL unblocked.
- Candidate B is a small pure-init slice, not game progress/runtime.
- No main changes; no original exe/assets modified.
