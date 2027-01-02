# LV1 callee contract analysis: `CALL rel16` at 0x235D -> 0x2EF8

Status: **static audit only; callee contract remains unresolved for AOT execution**.

## Binary identity / coordinates

- File: `VIKINGS.EXE`, SHA-256 `7EB81EC3C39BD96145671EC8616D48FBBC27C779485B61936DB38F962F79B21B`.
- MZ header: `0x200` bytes; file offset = load offset + `0x200`.
- Callsite: load `0x235D` (file `0x0255D`), bytes `E8 98 0B`, `CALL rel16 +0x0B98` -> target load `0x2EF8` (file `0x030F8`), return IP `0x2360`.
- Callee range: load `0x2EF8..0x2F81` inclusive (138 bytes), ending in `C3` (`RET near`) at load `0x2F81` (file `0x03181`).
- Boundary evidence: the preceding byte at load `0x2EF7` is `C3` (end of the previous routine); the next routine starts at load `0x2F82` (`3D FF FF ...`), which also has an independent `CALL` xref from load `0x3E7B`.
- Inbound xref scan (naive `E8` rel16 scan over the load module) found exactly one caller of `0x2EF8`: the `CALL` at `0x235D` (Candidate A).
- The callee contains one nested near call at `0x2F37` (`E8 C1 4A` -> `0x79FB`, file `0x7BFB`), whose routine spans `0x79FB..0x7A43` and contains four `RET`s (`0x7A31`, `0x7A38`, `0x7A40`, `0x7A43`). Another caller of `0x79FB` exists at `0x2A5E`.
- Addendum (2026-12-31, Task 2): the bytes at `0x7A44` (`BA 03 00 F7 F2 ...`) are **not** proven to be the next routine. They form an unreferenced code-like/data island (`0x7A44..0x7A5B`) with no external branch/far-pointer xref, an always-faulting `DIV DX` (`F7 F2`) prologue, and an ascending word table from `0x7A5C`; see `docs/CALL_CONTRACT_PORT_0x201.md` §7 and the machine-checked golden `tests/golden/lv1_call_2ef8_port201.json` (`unreferenced_island_7A44`).
- Addendum (2026-12-31): the full machine-verified contract, global lifecycle (`0x86D2..0x86DE`, `0x03CC`, `0xA39E`, `0xA3A2`), init/calibration context (`0x2A55`, `0x79A8`), the keyboard ISR at `0x6440` (producer of `0x86DE`), and the minimum device/IF/timing model are documented in `docs/CALL_CONTRACT_PORT_0x201.md`; verify with `scripts/verify_lv1_call_2ef8_port201.py <exe>`.

## Linear disassembly of callee `0x2EF8..0x2F81`

```text
2EF8  C7 06 DC 86 00 00     mov  word ptr ds:[0x86DC], 0
2EFE  F7 06 DA 86 FF FF     test word ptr ds:[0x86DA], 0xFFFF
2F04  74 64                 je   0x2F6A
2F06  BA 01 02              mov  dx, 0x201
2F09  EC                    in   al, dx
2F0A  F7 D0                 not  ax
2F0C  A9 10 00              test ax, 0x0010
2F0F  74 06                 je   0x2F17
2F11  81 0E DC 86 00 80     or   word ptr ds:[0x86DC], 0x8000
2F17  A9 20 00              test ax, 0x0020
2F1A  74 06                 je   0x2F22
2F1C  81 0E DC 86 00 40     or   word ptr ds:[0x86DC], 0x4000
2F22  A9 40 00              test ax, 0x0040
2F25  74 05                 je   0x2F2C
2F27  83 0E DC 86 40        or   word ptr ds:[0x86DC], 0x0040
2F2C  A9 80 00              test ax, 0x0080
2F2F  74 06                 je   0x2F37
2F31  81 0E DC 86 80 00     or   word ptr ds:[0x86DC], 0x0080
2F37  E8 C1 4A              call 0x79FB
2F3A  3B 06 D2 86           cmp  ax, word ptr ds:[0x86D2]
2F3E  7F 06                 jg   0x2F46
2F40  81 0E DC 86 00 01     or   word ptr ds:[0x86DC], 0x0100
2F46  3B 06 D4 86           cmp  ax, word ptr ds:[0x86D4]
2F4A  7C 06                 jl   0x2F52
2F4C  81 0E DC 86 00 02     or   word ptr ds:[0x86DC], 0x0200
2F52  3B 1E D6 86           cmp  bx, word ptr ds:[0x86D6]
2F56  7F 06                 jg   0x2F5E
2F58  81 0E DC 86 00 04     or   word ptr ds:[0x86DC], 0x0400
2F5E  3B 1E D8 86           cmp  bx, word ptr ds:[0x86D8]
2F62  7C 06                 jl   0x2F6A
2F64  81 0E DC 86 00 08     or   word ptr ds:[0x86DC], 0x0800
2F6A  81 3E CC 03 00 80     cmp  word ptr ds:[0x03CC], 0x8000
2F70  74 01                 je   0x2F73
2F72  C3                    ret
2F73  F7 06 DC 86 FF FF     test word ptr ds:[0x86DC], 0xFFFF
2F79  74 06                 je   0x2F81
2F7B  C7 06 DC 86 FF FF     mov  word ptr ds:[0x86DC], 0xFFFF
2F81  C3                    ret
```

## Linear disassembly of nested callee `0x79FB..0x7A43`

```text
79FB  8B 0E 9E A3           mov  cx, word ptr ds:[0xA39E]
79FF  BA 01 02              mov  dx, 0x201
7A02  FA                    cli
7A03  EE                    out  dx, al
7A04  EC                    in   al, dx
7A05  EC                    in   al, dx
7A06  F6 D0                 not  al
7A08  A8 03                 test al, 0x03
7A0A  E1 F9                 loope 0x7A05
7A0C  E3 33                 jcxz 0x7A41
7A0E  89 0E A2 A3           mov  word ptr ds:[0xA3A2], cx
7A12  24 03                 and  al, 0x03
7A14  8A E0                 mov  ah, al
7A16  80 F4 03              xor  ah, 0x03
7A19  EC                    in   al, dx
7A1A  F6 D0                 not  al
7A1C  84 C4                 test ah, al
7A1E  E1 F9                 loope 0x7A19
7A20  F8                    clc
7A21  F6 C4 FF              test ah, 0xFF
7A24  74 0C                 je   0x7A32
7A26  F6 C4 01              test ah, 0x01
7A29  75 0E                 jne  0x7A39
7A2B  A1 A2 A3              mov  ax, word ptr ds:[0xA3A2]
7A2E  8B D9                 mov  bx, cx
7A30  FB                    sti
7A31  C3                    ret
7A32  A1 A2 A3              mov  ax, word ptr ds:[0xA3A2]
7A35  8B D8                 mov  bx, ax
7A37  FB                    sti
7A38  C3                    ret
7A39  8B 1E A2 A3           mov  bx, word ptr ds:[0xA3A2]
7A3D  8B C1                 mov  ax, cx
7A3F  FB                    sti
7A40  C3                    ret
7A41  F9                    stc
7A42  FB                    sti
7A43  C3                    ret
```

## Observed contract (derived from the listing; not yet validated dynamically)

### Entry state

- Candidate A only calls `0x2EF8` when the `TEST word ptr [0x86DA], 0xFFFF` at `0x2355` produced `ZF=0`, i.e. when `[0x86DA] != 0`. Inside the callee the same test at `0x2EFE` therefore also takes the fall-through path, so the port-`0x201` branch is always entered on the only currently-known taken path.
- No stack arguments are popped or read; the routine only uses the return IP pushed by `CALL`.
- Reads from memory: `[0x86DA]`, `[0x86D2]`, `[0x86D4]`, `[0x86D6]`, `[0x86D8]`, `[0x03CC]`, `[0xA39E]` (nested), `[0xA3A2]` (nested read-back).
- All absolute operands are `DS`-relative (`ds:` or default segment) in 16-bit real mode; `0x79FB` also depends on direction/segment assumptions only for `ds:` accesses and stack via `SS:SP`.

### Device I/O and privileged operations (blocking)

- `IN AL, DX` with `DX=0x0201` at `0x2F09`.
- `0x79FB` performs `OUT DX, AL`, repeated `IN AL, DX`, `CLI` and `STI` on port `0x0201`, with `LOOP`-based timing loops driven by `[0xA39E]`.
- Port `0x0201` is the PC gameport (joystick) interface; reading it returns hardware-dependent bits and the writes at `0x7A03` trigger the port's analog timing behavior. `CLI/STI` change interrupt-enable state and cannot be modelled as ordinary memory/register operations.
- Consequently the callee's observable result (`AX`, `BX`, `[0x86DC]`, timing) depends on an external device/port model and on CPU cycle timing; it is not derivable from the flat 64 KiB guest memory + `GuestState` model alone.

### Memory writes

- `0x2EF8`: `word [0x86DC] = 0` (always, before any branch).
- Taken path (`[0x86DA] != 0`):
  - optionally sets bits `0x8000`, `0x4000`, `0x0040`, `0x0080` in `[0x86DC]` based on the inverted `IN` value;
  - after `0x79FB`, optionally sets bits `0x0100`, `0x0200`, `0x0400`, `0x0800` in `[0x86DC]` based on comparisons with `[0x86D2..0x86D8]`;
  - `0x79FB` can write `word [0xA3A2]`.
- Tail at `0x2F6A`:
  - if `[0x03CC] == 0x8000` and `[0x86DC] != 0`, overwrites `[0x86DC] = 0xFFFF`;
  - otherwise returns without further writes.

### Register / flag effects

- Clobbered (not preserved): `AX` (modified by `IN`/`NOT` and by `0x79FB`), `BX` and `CX` (by `0x79FB`), `DX` (`0x201`), and flags (last `TEST`/`CMP` result, plus nested `CMP`/`TEST`).
- Preserved: `SI`, `DI`, `BP`, `SP` (stack balanced: one `CALL`, each return path executes `RET`), `DS`, `ES`, `SS` (no segment register writes observed).
- `0x79FB` does not preserve `CX`/`AX`/`BX`; it relies on `CLI` earlier and performs `STI` on every return path (including the `STC` timeout path at `0x7A41..0x7A43`).
- Flags at return from `0x2EF8` are whatever the last instruction before `RET` set (`CMP` at `0x2F6A` or `TEST` at `0x2F73`), not a defined preserved flag set.

### Stack contract

- Near `CALL` at `0x235D` pushes the 16-bit return IP `0x2360` onto `SS:SP` (`SP -= 2`, little-endian write at `SS:SP`).
- `RET` at `0x2F81` pops that word back to `IP`, restoring `SP += 2`, so the stack effect of `0x2EF8` itself is zero.
- Internal call `0x2F37 -> 0x79FB` is likewise a balanced near call/ret pair on the same stack.

## Conclusion

The generic near-`CALL` transfer mechanism is clear (push return IP on `SS:SP`, jump to target, `RET` pops it), but the **callee contract of `0x2EF8` cannot be honestly resolved as AOT guest code in the current model**:

1. it executes `IN AL, 0x201` and calls `0x79FB`, which executes `OUT`/`IN`/`CLI`/`STI` with timing loops on port `0x0201`;
2. its outputs depend on joystick port hardware state and timing, and on the mutable global words `[0x86D2..0x86D8]`, `[0x03CC]`, `[0xA39E]`, `[0xA3A2]`;
3. representing those effects would require an explicit device model and interrupt-flag/timing semantics that are outside the current `GuestState` + guest-memory ABI.

Therefore the ZF==0 path of Candidate A remains intentionally blocked by default (`allow_call_failfast_stub` only emits a harness fail-fast), and `CALL rel16` codegen stays fail-fast until one of the following is provided:

- an explicit, deterministic device model for port `0x0201` plus `CLI/STI` and timing semantics, and lifted code for both `0x2EF8` and `0x79FB`; or
- a documented proof that restricts inputs to the ZF==1 path (which skips `0x2EF8` entirely), with the ZF==0 path still rejected at runtime by contract.

The ZF==1 path is the only path currently safe to execute in the restricted Candidate A harness; it avoids the call but still depends on the documented initial memory/DS contract for `[0x86DA]`, `[0x86DC]`, `[0x86DE]`, `[0x03B6]`, `[0x03B8]`, `[0x03BA]`.
