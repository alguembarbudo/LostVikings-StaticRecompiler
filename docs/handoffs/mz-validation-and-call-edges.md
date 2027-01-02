# Handoff: strict MZ validation and CFG call-edge semantics

Date: 2027-01-02

## Integration basis

This work was started from the then-current `feat/guest-state-segmented-runtime` branch, after discovering that the earlier CFG/MZ work branch had diverged substantially from the integration branch. The current integration's expanded decoder, discovery logic, CLI commands, and existing candidate work were preserved. This branch contains only targeted refinements to that current state.

## Changes

- Replaced the minimal MZ header/load-image parser with strict full-file validation:
  - validates `MZ` signature;
  - derives file size from `e_cp/e_cblp` and requires exact match;
  - validates header extent and relocation table bounds;
  - extracts the load image without changing it;
  - parses each relocation as its original `segment:offset` pair;
  - computes the relocation word's load-image offset as `segment * 16 + offset`;
  - rejects relocation words that extend outside the load image.
- Preserved the existing `MzInfo`, `parse_header`, and `load_image` interfaces used by the current CLI.
- Added synthetic tests for valid header/image/relocation parsing, bad signature, relocation-table bounds, page/file-size errors, and relocation targets outside the image.
- Added `CallContinuation` as a distinct CFG edge kind. Direct, far, known-table indirect, and unresolved indirect calls now identify their return-site edge as a call continuation instead of ordinary fallthrough.
- The `discover` CLI report now exposes the 16-bit address model and the number of load-image bytes beyond its addressable 64-KiB window.
- Added `address::CodeAddress` with non-truncating `CS:IP -> load-image offset` conversion, checked image bounds, and near rel8/rel16 target arithmetic that preserves 16-bit IP wrap. The CLI now uses this type when converting the MZ entry point.

## Explicit limitation

The LV1 load image is larger than 64 KiB (the audited size is `0x22990`). The current discovery API still uses `u16` offsets. The new `CodeAddress` type establishes correct coordinate arithmetic but is not yet threaded through decoder/discovery edges. This branch makes the limitation visible; it does **not** claim whole-image CFG coverage. The remaining tail cannot be represented by current discovery offsets, and far-segment code-address semantics still need a dedicated address model.

## Validation

Tests were authored but not executed in this environment. No result from `cargo test`, `cargo fmt --check`, or a run against the original executable is claimed. Required checks in a Rust-capable checkout:

```powershell
cargo fmt --check
cargo test
cargo run -p lv1-static-recomp -- discover --exe "<path-to-VIKINGS.EXE>"
```

The original executable remains an external read-only input and is not committed.
