# Audit ? LV2 `LOSTV95.EXE` (Win95 PE32)

Status: **read-only static inspection** (no execution, no extraction).

## Identity
- Local path: `C:\Games\Lost Vikings 2\LOSTV95.EXE`
- Size: 592896 bytes
- MD5: `82a9074ae28edc4a036418b8ebace80e`
- SHA-256: `148DDA0E29162ADEF0BB32F0BC43F82A66BEA29A36EC94D0E01D822328AF9C15`
- Format: PE32 (Optional header 0x10B)

## PE header
- Machine: 0x14C (i386/x86 32-bit)
- Sections: 6
- Characteristics: 0x10E
- Entry RVA: 0x56C00
- ImageBase: 0x400000
- Subsystem: 2 (Windows GUI)
- DLL characteristics: 0x0

## Data directories (present)
- IMPORT: RVA 0xCB000 size 0x8C
- RESOURCE: RVA 0xCC000 size 0x5F0
- BASERELOC: RVA 0xCD000 size 0x65CC
- IAT: RVA 0xCB298 size 0x20C

## Sections
| Name | VA | VSize | RawPtr | RawSize | Chars |
|---|---:|---:|---:|---:|---:|
| .text | 0x1000 | 0x604DC | 0x400 | 0x60600 | 0x60000020 |
| .rdata | 0x62000 | 0x5A3 | 0x60A00 | 0x600 | 0x40000040 |
| .data | 0x63000 | 0x670E4 | 0x61000 | 0x27C00 | 0xC0000040 |
| .idata | 0xCB000 | 0xD1C | 0x88C00 | 0xE00 | 0xC0000040 |
| .rsrc | 0xCC000 | 0x5F0 | 0x89A00 | 0x600 | 0x40000040 |
| .reloc | 0xCD000 | 0x6BAA | 0x8A000 | 0x6C00 | 0x42000040 |

## Imports (summary)
- `DDRAW.dll`: DirectDrawCreate
- `WINMM.dll`: joyGetPosEx, timeGetTime
- `DSOUND.dll`: DirectSoundCreate
- `KERNEL32.dll`: file/process/thread/memory/heap/locale/env/stdhandle APIs (see import list captured in audit notes)
- `USER32.dll`: window/message/input APIs
- `GDI32.dll`: palette/DC/bitmap/text APIs

## Classification
- **Direct evidence:** PE32 Win32 x86 GUI executable with DirectDraw/DirectSound/WinMM surface.
- **Implication:** frontend is x86-32 PE/Win32 (different loader/runtime from DOS/LE). Needs import/HLE mapping and relocation-aware loading.

## Next static steps
1. Dump full import thunks/IAT names (complete list) and relocation blocks.
2. Map `.text` entry and candidate functions (small, low API dependency) for PoC.
3. Identify Win32 runtime services required by selected function.
