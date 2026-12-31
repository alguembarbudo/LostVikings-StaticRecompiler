# LV1 Candidate A golden decode verification

Status: automated independent verification available; human review sign-off still tracked by the validation gate.

## Artifacts

- Golden artifact: `tests/golden/candidate_a_decode.json`.
  - Records binary SHA-256, header size, candidate boundaries, previous/next boundary bytes, xref counts, and all 14 instructions with source offset, length, raw bytes, mnemonic, IR-style op name, and operands.
- Verifier: `scripts/verify_candidate_a_decode.py`.
  - Self-contained x86-16 subset decoder; it does **not** import or reuse the Rust decoder/codegen.
  - Reads the original executable read-only; never writes to it.
  - Verifies SHA-256, MZ header size, boundary bytes, raw candidate bytes, per-instruction decode/operands, contiguous coverage, and the E8/E9 rel16 xref scan (`7` xrefs to entry `0x2352`, `0` into the middle `0x2353..0x237E`).

## How to run

```powershell
python scripts\verify_candidate_a_decode.py "C:\Games\Lost Vikings 1\VIKINGS.EXE"
```

Expected output:

```text
SHA256_OK 7EB81EC3C39BD96145671EC8616D48FBBC27C779485B61936DB38F962F79B21B
HEADER_OK 0x0200
DECODE_OK 14/14
XREF_OK entry=7 middle=0 sources=0x001E,0x0169,0x0191,0x04E3,0x04F1,0x089D,0x1C1F
GOLDEN_DECODE_PASS
```

Exit code is `0` only when every check passes; any byte/hash/decode/xref mismatch prints `FAIL: ...` and exits `1`.

## Scope / limitation

- This verifies the static decode/boundaries/xrefs for Candidate A against one hash-identified executable and the committed golden.
- It does not execute guest code and does not resolve the callee `0x2EF8` contract or the MZ segment/relocation model.
- No executable, ROM, DAT, or machine-specific path is stored in the repository; the path is passed at runtime.
