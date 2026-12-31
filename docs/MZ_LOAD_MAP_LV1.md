# LV1 `VIKINGS.EXE` MZ load/relocation map

Status: static verification with machine-checked golden; supports the `DS = load_seg + 0x184E` DGROUP model for Candidate A. This is a load-image map, not a full OS/PSP loader implementation.

## Identity and artifacts

- Original file: `VIKINGS.EXE`, SHA-256 `7EB81EC3C39BD96145671EC8616D48FBBC27C779485B61936DB38F962F79B21B`.
- Golden map: `tests/golden/lv1_mz_load_map.json`.
- Verifier: `scripts/verify_lv1_mz_load_map.py`.
- Run (path passed at runtime, read-only):
  ```powershell
  python scripts\verify_lv1_mz_load_map.py "C:\Games\Lost Vikings 1\VIKINGS.EXE"
  ```

## MZ header facts (verified)

| Field | Value | Meaning here |
|---|---:|---|
| `e_magic` | `0x5A4D` | `MZ` |
| `e_cblp` | `0x0190` | 400 bytes in last page |
| `e_cp` | `0x0116` | 278 pages -> file size `0x22B90` (142224) |
| `e_crlc` | `93` | relocation entries |
| `e_cparhdr` | `0x0020` | 32 paragraphs -> header size `0x200` |
| `e_minalloc` | `0x0000` | no additional paragraphs required |
| `e_maxalloc` | `0xFFFF` | maximum requested |
| `e_ss` | `0x2289` | initial stack segment, relative to load segment |
| `e_sp` | `0x0100` | initial SP |
| `e_ip` | `0x0000` | initial IP |
| `e_cs` | `0x0000` | initial CS, relative to load segment |
| `e_lfarlc` | `0x003E` | relocation table file offset |
| `e_ovno` | `0x0000` | overlay number |

Derived layout:

- Total file size from `e_cp`/`e_cblp`: `278 * 512 - (512 - 400) = 0x22B90` (matches actual file length).
- MZ header size: `e_cparhdr * 16 = 0x200` (file offsets `0x000..0x1FF`).
- Load image size: `0x22B90 - 0x200 = 0x22990` bytes (load offsets `0x00000..0x2298F`).
- Entry: `CS:IP = (load_seg + 0x0000):0x0000` -> load offset `0x00000`.
- Initial stack: `SS:SP = (load_seg + 0x2289):0x0100` -> `SS` load offset `0x22890`, top `SP` load offset `0x22990`, i.e. the stack region `0x22890..0x2298F` is the last 256 bytes of the load image. The stack top equals the end of the load image (stack grows down into the image tail).

## Relocation table (verified)

- File range `0x003E..0x01B1` (`0x1B2` exclusive), 93 entries of `(offset, segment)` 16-bit words.
- All 93 relocation target load offsets `(segment << 4) + offset` lie inside the load image; maximum target is `0xC5F9`.
- No relocation target falls inside the Candidate A range `0x2352..0x237E`, and none overlaps the Candidate A data words `DS:0x86DA`, `0x86DC`, `0x86DE`, `0x03B6`, `0x03B8`, `0x03BA` (under the DGROUP mapping below).
- Pre-relocation word values at the targets (histogram): `0x0000 x2`, `0x07A6 x3`, `0x0BAD x29`, `0x0C83 x54`, `0x184E x5`. The DOS loader adds the load segment to each of these words. These paragraph values (`0x0000`, `0x07A6`, `0x0BAD`, `0x0C83`, `0x184E`) are all within the load image (`<= 0x2298F` when shifted), consistent with a multi-segment program whose segment bases are expressed relative to the load segment.

## DGROUP / `DS` evidence

- The first routine called from the entry point is `0x2948` (entry `0x0000: CALL 0x2948`).
- At load `0x295A`: `B8 4E 18` = `MOV AX,0x184E`; the immediate at load `0x295B` is a relocation target, so after loader relocation `AX = load_seg + 0x184E`.
- At load `0x295D`: `8E D8` = `MOV DS,AX`; then the routine uses `DS:0x86AC`/`DS:0x86AE` for the saved interrupt 24 vector.
- At `0x296C..0x2977` it pushes that DS, temporarily switches `DS=CS` to install its own INT 24 handler, then `POP DS` restores it. It never saves the DOS-entry PSP value of `DS`, so the routine returns with `DS = load_seg + 0x184E`.
- Under `DS = load_seg + 0x184E` (load offset `0x184E0`):

  | Logical operand | Load offset | Initial image bytes |
  |---|---:|---|
  | `DS:0x86DA` | `0x20BBA` | `00 00` |
  | `DS:0x86DC` | `0x20BBC` | `00 00` |
  | `DS:0x86DE` | `0x20BBE` | `00 00` |
  | `DS:0x03B6` | `0x18896` | `00 00` |
  | `DS:0x03B8` | `0x18898` | `00 00` |
  | `DS:0x03BA` | `0x1889A` | `00 00` |

  These are zero-initialized data/BSS locations near the end of the load image. Under `DS = load_seg` the same offsets would point into printable text (`0x086DA` -> `"N GET HINTS..."`) and into code bytes (`0x003B6`), so `DS = load_seg + 0x184E` is the consistent runtime model for Candidate A globals; it also matches the explicit `MOV AX,reloc(0x184E); MOV DS,AX` sequence.
- Candidate A's caller `0x001E` (`CALL 0x2352`) executes in the main segment after the init chain that begins at entry `0x0000`; the program's `DS` is expected to remain the DGROUP value set by `0x2948`, with other routines preserving it around temporary changes.

## What this resolves and what remains open

Resolved/strengthened:

- MZ header, load-image size, entry and initial stack coordinates are machine-verified against the hash-identified file.
- The image is multi-segment; relocation data and the explicit `DS` load at `0x295A..0x295D` establish `DGROUP = load_seg + 0x184E`, mapping all Candidate A data operands into zero-initialized BSS within the load image.
- Candidate A's data words are not relocation targets, so their initial values are not modified by the DOS loader.

Still open:

- Full proof that no init routine between `0x2948` and the `CALL 0x2352` at `0x001E` leaves `DS` changed (static audit of all callees, including interrupt-time behavior).
- PSP creation/environment/PSP:0x2C and DOS interrupt service emulation; only the load image + register model is covered here.
- Human/golden review sign-off and the unresolved `0x2EF8` callee contract (`docs/CALLEE_CONTRACT_LV1_0x2EF8.md`).
- No original executable or machine-specific path is stored in the repository.
