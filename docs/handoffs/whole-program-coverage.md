# Handoff — whole-program coverage design

- Branch: `agent/whole-program-coverage`
- Base: `f2f3e0502b1a279dd3790fc592400ccabbf8d6e7`
- Commit: see branch head after this handoff commit.
- Scope: define evidence-backed whole-program coverage artifacts and analyzer phases.
- Changed: `docs/LV1_WHOLE_PROGRAM_COVERAGE.md`.
- Tests: not run. Documentation-only change; GitHub remote editing does not provide the local Windows build environment or original `VIKINGS.EXE`.
- Proven: existing repo status and documented candidate slices are function-level proofs, not whole-program coverage.
- Not claimed: complete CFG, function inventory, opcode coverage, runtime completeness, or a native game executable.
- Next implementation: reusable MZ coordinate parser + recursive direct-CFG discovery command, with synthetic unit tests; then run against local read-only `LV1_EXE`.
- Safety: no changes to `main`; no original binary/assets added; no destructive Git operations.
