# Audit — LV1 `VIKINGS.EXE` (DOS MZ)

Status: **read-only static inspection** (no execution, no extraction).  
Evidence: direct bytes/header parsing from local file.

## Identity
- Local path (provenance): `C:\Games\Lost Vikings 1\VIKINGS.EXE`
- Size: 142224 bytes
- MD5: `8807a952565c13e428988d87021095c8` (**matches provided public reference**)
- SHA-256: `7EB81EC3C39BD96145671EC8616D48FBBC27C779485B61936DB38F962F79B21B`
- Magic: `4D 5A ...` (MZ)

## MZ header (parsed)
- `e_cblp` (last page bytes)=0x0190 (400), `e_cp` (pages)=278
- image_end = (pages-1)*512 + last_page = 0x22B90 (142224) ; extra bytes beyond image = 0
- `e_crlc` (reloc count)=93, `e_cparhdr`=32 (header size 0x200)
- `e_minalloc`=0, `e_maxalloc`=0xFFFF
- `SS:SP` = `2289:0100`
- checksum = 0
- `IP:CS` (entry) = `0000:0000` (linear entry in load module = 0x0)
- `e_lfarlc` (reloc table offset) = 0x003E (62)
- `e_ovno` = 0
- `e_lfanew` = 0x00540000 (outside file; no PE/NE/LE signature) — not corruption evidence by itself.

## Relocations (93)
- First 10: (seg 0, off 0x54), (0,0x62), (0,0x6A), (0,0x6F), (0,0x89), (0,0x97), (0,0x9F), (0,0xA4), (0,0xBE), (0,0xC9)
- Last 5: (0,0x78BB), (0,0x790B), (0,0x7947), (0,0x7958), (0,0x797C)
- **Correction from the subsequent full-table review:** relocation segment fields are not all zero; observed values include `0x0000` and `0x0BAD`. The table must retain the original segment:offset pair as evidence. Do not assume `segment*16+offset` is the runtime address for every relocation without first establishing the executable's load model and segment-register state.
- Example relocation with segment `0x0BAD`: arithmetic `0x0BAD*16 + offset = 0x0BF18`; corresponding file offset reported as `0x0C118`. This is a mapping calculation, **not proof of runtime DS/base semantics**.

## Entry bytes (load module offset 0x0)
`E8 45 29 E8 83 29 E8 AF 2A E8 55 75 E8 F0 67 E8 91 2C E8 A3 08 E8 68 10 C7 06 9C A3 01 00 E8 31 ...`
- Decodes as a chain of near `CALL rel16` instructions (16-bit) — consistent with DOS real-mode MZ code, but not sufficient alone to prove the complete runtime memory model.

## Extender/packer markers
- No `DOS/4G`, `Rational Systems`, `PMODEW`, `CauseWay`, `DOSX`, `PKLITE`, `LZEXE`, `EXEPACK` markers detected in initial scan. (Not a total proof; deeper scan needed.)

## Associated data file (provenance caveat)
- `C:\Games\Lost Vikings 1\DATA.DAT` (1570444 B) MD5 `74beea6aa1e49bfda07ad03ff9c2bbdf` SHA256 `3701EC4D6FCBE0F7D0BD82249CAD769C70C1D58D2A1A9467EE813FF0AFEEDF64`
- Does **not** match provided reference MD5 `d0f8a04202070a54d1909758ecd962b5`.
- Also differs from akaWolf clone DATA.DAT MD5 `6246864aa30778daf5552021ce0dd654`.
- Treat executable/data as independent provenance until matched.

## Classification
- **Direct evidence:** MZ DOS executable, 16-bit code at entry, relocations present.
- **Hypothesis (to validate):** conventional real-mode DOS executable (no extender payload). Needs segment/load-image reconstruction and control-flow confirmation.

## Next static steps
1. Reconstruct load image and relocation targets while preserving every original segment:offset entry.
2. Resolve loader/load-model assumptions and segment-register state; distinguish file offsets, load-module offsets, and runtime addresses.
3. Validate the selected small function's boundaries, CFG, input/output state, and dependencies before authorizing lifting or backend implementation.
