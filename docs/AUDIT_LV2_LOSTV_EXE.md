# Audit ? LV2 `LOSTV.EXE` (DOS/4G + LE)

Status: **read-only static inspection** (no execution, no extraction).

## Identity
- Local path: `C:\Games\Lost Vikings 2\LOSTV.EXE`
- Size: 857415 bytes
- MD5: `d70e0c133c32e3a6cacd0cf9fb17f7e5`
- SHA-256: `27665996607FC07B50B64B8ACF0E816E62287222D1D9C4E37000D5A285A80A40`
- Magic: MZ (`4D 5A ...`)

## MZ stub header
- pages=123, last_page=116, image_end=0xF474, header_paras=32 (0x200)
- extra bytes beyond MZ image: 794835 (payload appended)
- reloc_count=78, e_lfarlc=0x1E
- `CS:IP=01BD:2382`, `SS:SP=0121:0340`, e_ovno=0
- e_lfanew points outside MZ image / not a PE/NE/LE header at that location (MZ stub behavior).

## Extender markers (direct)
- `DOS/4G` at 0x25C
- `Rational Systems` at 0x272
- `WATCOM` at 0x22F63

## Embedded LE payload (direct)
- LE signature at file offset **0x28FEC** (167916).
- CPU=2 (Intel 386), OS=1, module flags=0x200
- module pages=140, page size=4096, last page size=1779
- data pages offset=0x1F800
- Entry: object=1, EIP=0xE24C
- Stack: object=3, ESP=0x39440

### LE objects
| Object | vsize | reloc base | flags | page index | page entries | Notes |
|---:|---:|---:|---:|---:|---:|---|
| 1 | 0x64F75 | 0x10000 | 0x2045 | 1 | 101 | Executable/readable 32-bit code object (entry here) |
| 2 | 0x345 | 0x80000 | 0x45 | 102 | 1 | Small data/readonly object (needs flag decode) |
| 3 | 0x39440 | 0x90000 | 0x2043 | 103 | 38 | Data/stack/BSS-like (contains ESP object) |

## Classification
- **Direct evidence:** DOS/4G MZ stub + embedded 32-bit LE payload.
- **Implication:** not pure 16-bit real-mode. Recompilation target entry is LE object1:EIP (protected 32-bit), with DOS/4G runtime expectations.
- **Hypothesis pending:** exact fixup/import requirements and DOS/4G service usage need full LE fixup/map parse.

## Related local binaries (same DOS/4G+LE pattern)
- `THEVOICE.EXE` (638874 B, MD5 `e194e76c97f0987d113fbcb8d6129aa0`, SHA256 `B2EAE437EE2B99DF622C1206DE2A1B9D1C484957CC445F17A7BEAFB77AE02A50`) ? LE @0x290A4, entry obj1 EIP 0xF264, 3 objects. Auxiliary.
- `SFADEMO.EXE` (542179 B, MD5 `9646d1173bb6e53b75450472f788594b`, SHA256 `0BBF332C5DD551349E271D82F0C78A154D614C1521839345E9ED92E2008A4FEE`) ? LE @0x37F34, entry obj1 EIP 0xDFD0, 2 objects. Demo.

## Next static steps
1. Parse LE object page map, fixup page table, fixup records.
2. Identify imports/entry bundles and DOS/4G extender requirements.
3. Map code object bounds and locate small candidate function for later PoC.
