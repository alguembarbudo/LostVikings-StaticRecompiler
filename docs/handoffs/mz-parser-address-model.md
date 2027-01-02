# Handoff: MZ parser and whole-image address boundary

Date: 2027-01-02

## Delivered on this branch

- Added `crates/lv1-static-recomp/src/mz.rs`, a strict read-only MZ parser.
- Parses the 28-byte MZ header fields used by this tool, validates the DOS-declared file size and header extent, and extracts the load image.
- Parses relocation entries as original `segment:offset` pairs and computes each relocation word's load-image byte offset as `segment * 16 + offset`.
- Rejects relocation words that would extend outside the load image. It does not apply relocation values or infer code roots.
- Exposed the module through `lib.rs`.
- Added `inspect-mz --file <PATH>` to the CLI. It reads the supplied file and prints image geometry, entry/stack coordinates, and every relocation entry.

## Synthetic test coverage added

- Valid MZ with one relocation: header/load-image split, entry, stack, relocation coordinate, and unchanged image bytes.
- Bad signature.
- Relocation table outside the declared header.
- Invalid last-page byte count.
- Declared file-size mismatch.
- Relocation target word outside the load image.

These tests have been authored but **not executed** in this environment.

## Important architectural blocker

The real LV1 MZ load image is larger than 64 KiB (the audited image size is 0x22990). The existing decoder and CFG discovery use `u16` offsets and index a flat byte slice with those offsets. They therefore cannot address the full load image, and a naive call to `discover(load_image, &[Root { offset: entry_ip, ... }])` would only cover offsets in the first 64-KiB window.

Do not widen only `Root.offset` and cast back to `u16`: that would silently alias distinct addresses. The next architecture step must explicitly represent code addresses, at minimum as a segment-relative `CS:IP` pair or a checked wider load-image offset with segment context. Near branches and near calls must remain within their current code segment; far transfers and segment-register changes need separate semantics. The initial MZ `CS:IP` is a root, but the load-image linear coordinate is `CS * 16 + IP`, not simply `IP`.

## Next steps

1. Define the canonical code-address type and conversion rules between MZ load-image offsets and `CS:IP`.
2. Add a decoder entry point that accepts a checked load-image offset without truncation, while preserving 16-bit IP wrap semantics for relative control flow.
3. Make CFG edges carry the canonical address type and distinguish near/far control transfers.
4. Add synthetic tests crossing the 64-KiB boundary and for 16-bit IP wrap.
5. Only then wire MZ entry-point discovery to the recursive CFG engine and emit coverage reports.

## Validation status

No Rust compiler/test execution or run against the original `VIKINGS.EXE` is claimed. The parser/CLI changes need `cargo fmt --check`, `cargo test`, and `cargo run -p lv1-static-recomp -- inspect-mz --file <path>` in a Rust-capable checkout. The original executable remains an external read-only input and is not added to the repository.
