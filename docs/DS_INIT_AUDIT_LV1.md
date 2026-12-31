# LV1 DS init-chain audit (entry -> Candidate A callsite)

Status: **strong static evidence, not a total proof**. The direct entry path establishes `DS = load_seg + 0x184E` (DGROUP) in `0x2948`, and the scanned init routines on the path to the Candidate A callsite contain no DS-mutating instructions except that controlled setup. Remaining uncertainty is the full callee/far-call/IRQ graph below `0x7561` and other deep callees.

## Scope

- Binary: `VIKINGS.EXE`, SHA-256 `7EB81EC3C39BD96145671EC8616D48FBBC27C779485B61936DB38F962F79B21B` (read-only; path supplied at runtime).
- Question: is `DS == load_seg + 0x184E` at load `0x001E` (`CALL 0x2352`, Candidate A)?
- Evidence source: raw bytes from the executable + independent objdump-based scan (`scripts/verify_lv1_ds_init_audit.py`, `tests/golden/lv1_ds_init_audit.json`). No Rust decoder reuse.

## Entry chain (verified)

Load `0x0000..0x0020` (file `0x0200..0x0220`):

| Load offset | Instruction | Effect |
|---:|---|---|
| `0x0000` | `CALL 0x2948` | init; establishes DGROUP DS |
| `0x0003` | `CALL 0x2989` | file/load/joystick detect |
| `0x0006` | `CALL 0x2AB8` | segment/resource setup |
| `0x0009` | `CALL 0x7561` | sound/init (far calls into 0x0BAD segment) |
| `0x000C` | `CALL 0x67FF` | video mode init |
| `0x000F` | `CALL 0x2CA3` | state init |
| `0x0012` | `CALL 0x08B8` | small init (calls 0x2CE4) |
| `0x0015` | `CALL 0x1080` | game-state globals init |
| `0x0018` | `MOV WORD PTR ds:[0xA39C], 0x0001` | DS memory write, no DS change |
| `0x001E` | `CALL 0x2352` | **Candidate A callsite** |

The entry sequence contains no `MOV DS,*`, `POP DS`, `LDS`, or far segment-register load.

## DGROUP establishment (`0x2948`, verified)

- `0x295A` `B8 4E 18` = `MOV AX,0x184E` (immediate word is relocation target; pre-relocation value `0x184E`, post-relocation `load_seg + 0x184E`).
- `0x295D` `8E D8` = `MOV DS,AX`.
- `0x2964..0x296B` stores old INT 24h vector through `DS:0x86AC/0x86AE`.
- `0x296C` `PUSH DS`; `0x296D` `PUSH CS`; `0x296E` `POP DS` (temporary `DS=CS` for INT 21h AH=25h); `0x2975` `INT 21h`; `0x2977` `POP DS` (restores DGROUP).
- `0x2978` `CALL 0x6528`; `0x6528` saves/restores DS (`PUSH DS`/`POP DS`) and installs INT 09h handler, then `RET`.
- `0x2988` `C3` returns with DS still DGROUP.

Conclusion for `0x2948`: **sets DS to DGROUP and preserves it across its own body/known callee**.

## Init routine DS-mutation scan (verified)

The verifier disassembles each range with objdump and reports `push ds` / `pop ds` / `mov ds,*` / `lds` hits:

| Routine | Range scanned | DS-mutating hits | Result |
|---|---:|---:|---|
| `0x2948` | `0x2948..0x2989` | `0x295D mov ds,ax`, `0x296C push ds`, `0x296E pop ds`, `0x2977 pop ds` | controlled DGROUP setup + restore |
| `0x2989` | `0x2989..0x2AB8` | none | no DS mutation |
| `0x2AB8` | `0x2AB8..0x2CA3` | none | no DS mutation (ret `0x2CA2`) |
| `0x7561` | `0x7561..0x76BC` | none | no DS mutation in own body |
| `0x67FF` entry | `0x67FF..0x686F` | none | no DS mutation (ret `0x686E`) |
| `0x2CA3` | `0x2CA3..0x2CE4` | none | no DS mutation (ret `0x2CE3`) |
| `0x08B8` | `0x08B8..0x08C8` | none | no DS mutation |
| `0x1080` (to first ret) | `0x1080..0x11A1` | none | no DS mutation (ret `0x11A0`) |

`0x7561` body note: it makes far calls into segment `0x0BAD` (relocated) and passes callback pointer `CS:0x76BC` (`push cs; push 0x76BC; call 0BAD:07C3`). The callback at `0x76BC` begins with `pushf; cli; ...; push ds`.

Additional scan (verified): load window `0xBAD0..0xCAD0` (covers the 0x0BAD:xxxx far-call targets used by 7561, including up to `0x0BAD:0x0CDB`) contains 55 DS-related instructions: 25 `push ds`, 25 `pop ds`, 4 `mov ds,...`, 1 `lds` — balanced push/pop with DS switches only as `mov ds,ax` / `mov ds,WORD PTR cs:[...]` / `lds` inside that pattern. This is strong evidence the 0BAD sound-library segment preserves caller DS, but not a full path proof for every routine in the segment.

## Relevant callee evidence

- `0x6528` (called by `0x2948`): installs INT 09h; uses `push ds` / `pop ds` around `DS=CS` window; returns with `POP DS; RET` (`0x6544..0x6545`).
- `0x28A9` (DOS INT 21h wrapper, called by `0x2989`): preserves DS (explicit push/pop DS in its flag path; no DS change in fast path).
- `0x79A8` / `0x79FB` (called by `0x2989` joystick detect): use DS memory but contain no `mov ds`/`pop ds`/`lds`; `0x79FB` executes `CLI/STI` but no DS mutation.
- `0x0D9F` allocator (called by `0x2AB8`): normal path returns without touching DS; error path goes to `0x0DBA` which sets `DS=0x184E` and is noreturn/fatal.
- `0x1080` initializes many DS globals, including `DS:0x86DC=0`, `DS:0x86DE=0`, `DS:0x03B6=0`, `DS:0x03B8=0`; it does **not** write `DS:0x86DA`.

## `[86DA]` direct-write evidence (verified)

Direct displacement references to `0x86DA` in the whole load image: exactly 4.

| Load offset | Bytes | Kind | Meaning |
|---:|---|---|---|
| `0x2355` | `F7 06 DA 86 FF FF` | read | Candidate A `TEST word [DS:0x86DA], 0xFFFF` |
| `0x2A58` | `C7 06 DA 86 00 00` | write | joystick detect sets `0` |
| `0x2A7D` | `C7 06 DA 86 01 00` | write | joystick detect sets `1` |
| `0x2EFE` | `F7 06 DA 86 FF FF` | read | callee `0x2EF8` tests joystick flag |

No direct reference to `0x86DB` exists. The two writes are only in `0x2989`'s joystick-detect path (`0x2A55..0x2A83`): it clears `86DA`, calls `0x79A8`/`0x79FB`, returns early on failure (`JB 0x2A83`) leaving `86DA==0`, else stores calibration (`86D2/86D4/86D6/86D8`) and sets `86DA==1`.

## Conclusion

**Partial (strong static evidence).**

- **Proved by bytes:** `0x2948` establishes `DS = relocated 0x184E` and returns with it.
- **Proved by bytes/scan:** entry sequence `0x0000..0x001E` has no DS mutation; the scanned bodies of `0x2948,0x2989,0x2AB8,0x7561,0x67FF(entry),0x2CA3,0x08B8,0x1080(first-ret range)` contain no DS mutation except `0x2948`'s controlled set+restore.
- **Supported:** observed callees (`0x6528`, `0x28A9`, `0x79A8`, `0x79FB`, `0x0D9F` success path) preserve DS.
- **Not fully proved:** complete path-sensitive proof for every routine in `0x0BAD:*` and every callback/IRQ path reachable during init; indirect memory writes to DS-resident pointers; DOS/BIOS interrupt side effects beyond static scan. The 0BAD segment window used by 7561 far-calls is now scanned and shows balanced DS save/restore.
- **Practical implication:** the `DS = load_seg + 0x184E` model for the Candidate A callsite is strongly supported and consistent with all direct evidence; treat as evidenced assumption (very strong), not a whole-program formal proof.

## Reproduction

```powershell
python scripts\verify_lv1_ds_init_audit.py "<path-to-VIKINGS.EXE>"
```

Expected: `DS_INIT_AUDIT_PASS`.
