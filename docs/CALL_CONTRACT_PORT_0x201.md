# LV1 CALL `0x235D -> 0x2EF8` / port `0x201` device contract

Status: **contract and static evidence specified; device model not implemented; codegen unchanged**. The ZF==0 path of Candidate A remains fail-fast. This document defines the minimum deterministic device/CPU-state model required before the `CALL rel16` at load `0x235D` can be lifted honestly, and records the machine-verified static facts for `0x2EF8..0x2F81` and `0x79FB..0x7A43`.

The byte-level linear listings of both routines live in [`CALLEE_CONTRACT_LV1_0x2EF8.md`](CALLEE_CONTRACT_LV1_0x2EF8.md). This document adds the machine-checked golden/verifier, the global lifecycle context found around the routines, and the device model.

## 1. Binary identity and coordinates

- File: `VIKINGS.EXE` (DOS MZ), SHA-256 `7EB81EC3C39BD96145671EC8616D48FBBC27C779485B61936DB38F962F79B21B` (read-only; never copied into the repository).
- MZ header size: `0x200`; **file offset = load offset + `0x200`**.
- Callsite: load `0x235D` (file `0x255D`), bytes `E8 98 0B`, `CALL rel16 +0x0B98` -> `0x2EF8`; return IP `0x2360`.
- Callee `0x2EF8..0x2F81` inclusive: **138 bytes, 38 decoded instructions**, final `C3` at `0x2F81` (file `0x3181`).
- Nested routine `0x79FB..0x7A43` inclusive: **73 bytes, 38 decoded instructions**, final `C3` at `0x7A43` (file `0x7C43`).
- Boundary bytes (all pinned in the golden):
  - `0x2EF7 = C3` (previous routine end); `0x2F82.. = 3D FF FF` (`CMP AX,0xFFFF`, next routine).
  - `0x79FA = C3` (previous routine end); `0x7A44.. = BA 03 00` (see §7: unreferenced code-like/data island, **not** a proven routine entry).

## 2. Machine verification (independent of the Rust decoder)

- Golden: `tests/golden/lv1_call_2ef8_port201.json`.
- Verifier: `scripts/verify_lv1_call_2ef8_port201.py`. It reads the real exe, compares raw bytes, decodes the few fields it needs itself (rel16/rel8 targets, little-endian global addresses, MZ relocations), and cross-checks instruction boundaries with `C:\devkitPro\msys2\usr\bin\objdump.exe -m i8086` when available. It does **not** use the Rust crate.

```powershell
python scripts/verify_lv1_call_2ef8_port201.py "C:\Games\Lost Vikings 1\VIKINGS.EXE"
python scripts/verify_lv1_call_2ef8_port201.py --selftest "C:\Games\Lost Vikings 1\VIKINGS.EXE"
```

Expected final token: `PORT201_CONTRACT_PASS` (exit 0). The `--selftest` mode mutates four bytes **in memory only** (no executable copy is written) and requires every mutation to be detected (`SELFTEST_OK 4/4`). A synthetic same-size wrong image makes the script exit `1` with `FAIL:` lines.

Evidence index (task requirement -> golden field / verifier token):

| Requirement | Golden location | Verifier token |
|---|---|---|
| Routine bounds, byte spans, instruction counts | `routines[].start/end_*`, `boundaries` | `BYTES_OK`, `INSN_BYTES_OK`, `OBJDUMP_OK`, `BOUNDARIES_OK` |
| `IN`/`OUT` and port `0x0201` | `semantic_facts.port_0x201` | `PORT201_OK` |
| `CLI`/`STI`/`STC`, all-returns-STI | `semantic_facts.interrupt_flag` | `IF_OK` |
| Nested `CALL 0x2F37 -> 0x79FB` | `semantic_facts.nested_call` | `NESTED_CALL_OK` |
| Timing loops / branches / stack | `semantic_facts.control_flow`, `.stack` | `CONTROL_FLOW_OK` |
| Xref counts and addresses | `xref_scan` | `XREF_SCAN_OK` |
| Globals `0x86D2..0x86DE`, `0x03CC`, `0xA39E`, `0xA3A2` | `global_family` | `GLOBAL_FAMILY_OK` |
| Caller-side `0x86DE` access | `caller_context` | `CALLER_CONTEXT_OK` |
| Init/producer sequence and calibration | `init_context`, `related_context` | `INIT_CONTEXT_OK`, `RELATED_CONTEXT_OK` |

## 3. What `0x2EF8` does (verified structure)

1. `MOV word [DS:0x86DC], 0` (`0x2EF8`).
2. `TEST word [DS:0x86DA], 0xFFFF`; `JE 0x2F6A` (`0x2EFE/0x2F04`). When `[0x86DA] == 0` the port and the nested call are skipped entirely. On the only currently-known caller path (Candidate A `0x235D`), the same test at `0x2355` guarantees `[0x86DA] != 0`, so the fall-through below is taken.
3. Buttons: `MOV DX,0x0201` (`0x2F06`); `IN AL,DX` (`0x2F09`); `NOT AX`; then four `TEST AX,0x0010/0x0020/0x0040/0x0080` with conditional `OR word [0x86DC], ...`:

   | Inverted port bit | Test | Status bit ORed into `[0x86DC]` |
   |---|---|---|
   | `0x0010` (port bit 4) | `0x2F0C` | `0x8000` (`0x2F11`) |
   | `0x0020` (port bit 5) | `0x2F17` | `0x4000` (`0x2F1C`) |
   | `0x0040` (port bit 6) | `0x2F22` | `0x0040` (`0x2F27`, sign-extended `83 /0`) |
   | `0x0080` (port bit 7) | `0x2F2C` | `0x0080` (`0x2F31`) |

   Port bits 4..7 are the active-low gameport button inputs; `NOT` makes "pressed" produce a set bit. The mapping into the game's status word is deliberately non-uniform and is pinned byte-for-byte.
4. `CALL 0x79FB` at `0x2F37` (return `0x2F3A`). **`0x2EF8` does not inspect the returned carry flag**; it immediately compares `AX`/`BX` with the calibrated threshold words:

   | Compare | Branch | Status bit set when condition holds |
   |---|---|---|
   | `AX` vs `[0x86D2]` (`0x2F3A`), `JG 0x2F46` | `0x2F40 OR 0x0100` | `AX <= [0x86D2]` (low X) |
   | `AX` vs `[0x86D4]` (`0x2F46`), `JL 0x2F52` | `0x2F4C OR 0x0200` | `AX >= [0x86D4]` (high X) |
   | `BX` vs `[0x86D6]` (`0x2F52`), `JG 0x2F5E` | `0x2F58 OR 0x0400` | `BX <= [0x86D6]` (low Y) |
   | `BX` vs `[0x86D8]` (`0x2F5E`), `JL 0x2F6A` | `0x2F64 OR 0x0800` | `BX >= [0x86D8]` (high Y) |

5. Tail at `0x2F6A`: `CMP word [0x03CC], 0x8000`; `JE 0x2F73`; otherwise `RET` at `0x2F72` (flags = that `CMP`). At `0x2F73` it does `TEST [0x86DC],0xFFFF`; if zero, `JE 0x2F81`; otherwise `MOV [0x86DC],0xFFFF` (`0x2F7B`) and `RET` at `0x2F81`. Thus when the mode word `[0x03CC] == 0x8000` and any status bit exists, the word is forced to `0xFFFF`.

## 4. What `0x79FB` does (timing probe)

- Entry: `MOV CX,[DS:0xA39E]` (loop budget), `MOV DX,0x0201`.
- `CLI` at `0x7A02`; `OUT DX,AL` at `0x7A03` (any write to gameport `0x201` retriggers the analog RC discharge; the written value is not used by the device).
- First wait loop: `IN AL,DX` twice (`0x7A04/0x7A05`), `NOT AL`, `TEST AL,0x03`, `LOOPE 0x7A05` (`0x7A0A`). It exits when at least one of port axis bits 0/1 has cleared (or when `CX` exhausts). `JCXZ 0x7A41` (`0x7A0C`) selects the timeout path.
- On success it stores the remaining `CX` to `[0xA3A2]` (`0x7A0E`), computes `AH = raw_port_bits_0_1` from the last sample (`AND AL,3`; `MOV AH,AL`; `XOR AH,3`), then runs the second wait loop `IN AL,DX` (`0x7A19`), `NOT AL`, `TEST AH,AL`, `LOOPE 0x7A19` (`0x7A1E`) for the slower axis.
- `CLC` (`0x7A20`) and the `TEST AH,...`/`JE`/`JNE` chain select the register assignment:
  - `0x7A2B..0x7A31`: `AX=[0xA3A2]`, `BX=CX`, `STI; RET` (one axis ordering).
  - `0x7A32..0x7A38`: `AX=BX=[0xA3A2]`, `STI; RET` (both finished in phase 1).
  - `0x7A39..0x7A40`: `BX=[0xA3A2]`, `AX=CX`, `STI; RET` (other ordering).
  - `0x7A41..0x7A43`: `STC; STI; RET` timeout/error (`CF=1`; `AX/BX` not assigned by the routine).
- **Every return path executes `STI` immediately before `RET`** (verified for all four `RET`s), so `IF=1` after any exit. On success `CF=0` (the `TEST` at `0x7A21/0x7A26` clears it); on timeout `CF=1` from `STC`.

### Registers / flags / stack

- Clobbered by the pair: `AX`, `BX`, `CX`, `DX` (`DX=0x0201`), and flags. `SI/DI/BP` are untouched; no segment register is changed inside either routine.
- Neither routine contains `PUSH`/`POP` or BP-relative operands. `0x2EF8` has one near call (`0x2F37`) and two `RET`s (`0x2F72`, `0x2F81`); `0x79FB` has zero calls and four `RET`s. Each near call/ret is balanced, so the net stack effect of `0x2EF8` is **0 bytes** beyond the return IP it pops; no stack arguments are read.
- Flags at return from `0x2EF8` are not a preserved ABI: they are whatever the last `CMP` (`0x2F6A`) or `TEST` (`0x2F73`) left.

## 5. Global data family (`0x86D2..0x86DE`, `0x03CC`, `0xA39E`, `0xA3A2`)

The seven words `0x86D2, D4, D6, D8, DA, DC, DE` cover byte range `0x86D2..0x86DF`. Every site below is byte-pinned in `global_family.addresses` and checked against the exe (43 sites total, including in-routine accesses).

| Address | Role (evidence) |
|---|---|
| `0x86D2` | X-axis low threshold: written `0x2A66` from `AX-0x19`; read by `CMP` at `0x2F3A`. |
| `0x86D4` | X-axis high threshold: written `0x2A6C` from `AX+0x32`; read at `0x2F46`. |
| `0x86D6` | Y-axis low threshold: written `0x2A72` from `BX-0x19`; read at `0x2F52`. |
| `0x86D8` | Y-axis high threshold: written `0x2A79` from `BX+0x32`; read at `0x2F5E`. |
| `0x86DA` | Joystick present/calibrated flag: zeroed at `0x2A58`, set to `1` at `0x2A7D` only after a successful probe; gates polls at `0x2355` and `0x2EFE`. |
| `0x86DC` | Joystick status word built by `0x2EF8`; zeroed in global init at `0x10EB` and at `0x2EF8`; consumed at `0x2360`. |
| `0x86DE` | Keyboard/input status mask. ORed with `0x86DC` by Candidate A at `0x2363` (`0B 06 DE 86`). Maintained by the keyboard ISR entered at `0x6440` (`OR [0x86DE],DX` make at `0x647B`; `AND [0x86DE],DX` break at `0x648E`; forced `0xFFFF` at `0x651F`), and also fed by the input queue at `0x2DF5`/`0x2E02`; zeroed at `0x10E5`. |
| `0x03CC` | Input/mode word (module-wide observed values `0`, `1`, `0x8000`, `0x8002`). `0x2EF8` tests `==0x8000` at `0x2F6A`; the `0x8000` value is written at `0x1739`; the keyboard ISR tests it at `0x6458`. |
| `0xA39E` | Timing-loop budget / calibration factor. Read by `0x79FB` at `0x79FB` (`MOV CX,[A39E]`); calibrated by `0x79A8` (`ADD [A39E],0x10` at `0x79B4`, read at `0x79B9/0x79F7`). |
| `0xA3A2` | Remaining-counter snapshot from the axis probe: written at `0x7A0E`; read at `0x7A2B`, `0x7A32`, `0x7A39`. |

### Lifecycle context (why the globals have their values)

- **Init/calibration `0x2A55..0x2A83`** (pinned in `init_context`): `CALL 0x79A8` (`0x2A55`); `[0x86DA]=0` (`0x2A58`); `CALL 0x79FB` (`0x2A5E`); `JB 0x2A83` skips setup on timeout; otherwise `AX-0x19 -> [0x86D2]`, `AX+0x32 -> [0x86D4]`, `BX-0x19 -> [0x86D6]`, `BX+0x32 -> [0x86D8]`, then `[0x86DA]=1` (`0x2A7D`); `RET` at `0x2A83`.
- **Calibration routine `0x79A8..0x79FA`** (83 bytes; `related_context.calibration_79A8`): uses PIT channel 0 ports `0x40`/`0x43` (`OUT 0x43,AL` latch at `0x79BE/0x79DD`; `IN AL,0x40` at `0x79C2/0x79C9/0x79E2/0x79E8`; latched words stored at `0xA3A0/A3A1`), triggers the gameport (`MOV DX,0x201` at `0x79AE`; `OUT DX,AL` at `0x79CE`), runs a fixed `CX=[0xA39E]` busy loop (`LOOPE 0x79D0` at `0x79D6`; note `AH=0` from `MOV AX,0`, so the `TEST AH,0xFF` at `0x79D3` makes that loop count-driven), measures elapsed PIT ticks (`SUB`/`NEG` at `0x79EC/0x79F0`), and retries with `[0xA39E] += 0x10` while the elapsed count is below `0x1BF8` (`CMP` at `0x79F2`, `JL 0x79B1`). It returns the chosen budget in `AX`.
- **Keyboard ISR `0x6440`** (`related_context.keyboard_isr_6440`): `CLI`; saves registers/segments; `MOV BP,0x184E` (`0x644A`) whose immediate is an **MZ relocation fixup at load `0x644B`** (verified against the 93-entry relocation table), then `MOV DS,BP` (`0x644D`), so inside the ISR `DS = load_seg + 0x184E` — the same DGROUP paragraph the DS-relative globals assume; `IN AL,0x60` reads the scancode; the epilogue restores `DS` via `POP DS` at `0x64B4`, pulses keyboard port `0x61`, sends PIC EOI (`OUT 0x20,AL` at `0x64C6`) and `IRET` (`0x64C9`). This is corroborating evidence for the DS/DGROUP question tracked by task 3; it does not change this task's scope.

### Xref counts (naive whole-module `E8 rel16` scan, pinned)

- Callers of `0x2EF8`: exactly **1** — `0x235D`.
- Callers of `0x79FB`: exactly **2** — `0x2F37` (inside `0x2EF8`) and `0x2A5E` (init).
- Callers of `0x79A8`: exactly **1** — `0x2A55`.
- Module-wide `MOV DX,0x0201` (`BA 01 02`) sites: **3** — `0x2F06`, `0x79AE`, `0x79FF`.

## 6. Minimum device / CPU-state model required (future work)

The current runtime (`runtime/guest_rt.h`) provides registers, six arithmetic flags and segmented memory helpers only; `GuestState` has **no interrupt flag and no I/O/device state**, and the Rust decoder/IR/codegen implement only the Candidate A integer/memory subset (the existing `CallRel16` IR op is emitted as fail-fast). Lifting this call honestly requires all of the following together:

1. **Port I/O boundary**
   - Runtime hooks such as `guest_io_in8(GuestState*, uint16_t port) -> uint8_t` and `guest_io_out8(GuestState*, uint16_t port, uint8_t value)`, with the port number taken from `DX` (and, later, `imm8`).
   - Decoder/IR/codegen support for `IN AL,DX` (`EC`), `OUT DX,AL` (`EE`), and the immediate forms if other routines need them. These must not be lowered to ordinary guest-memory reads/writes.

2. **Gameport device for `0x0201` (minimum state)**
   - Button nibble (port bits 4..7, active-low) — the four values sampled at `0x2F09`.
   - Axis timing bits 0..3: a write to `0x201` (`0x7A03`, also `0x79CE`) retriggers the RC discharge; each axis bit reads `1` until its modeled discharge instant and `0` afterwards.
   - A deterministic time/sample source. The two `LOOPE` loops and the `JCXZ` timeout make the number of executed `IN`s depend on device state, so a pure register/memory model cannot reproduce `AX/BX/CX/[0xA3A2]`. The smallest testable version is a **scripted sample tape / scripted axis schedule**: each `IN` consumes a prescribed port byte (or a virtual tick counter advances on each `IN`), allowing golden differential tests without cycle-accurate analog simulation. A cycle-accurate RC+PIT model is a larger alternative, not a prerequisite for a deterministic harness.

3. **Interrupt flag and privileged instructions**
   - Add `IF` to guest CPU state; `CLI` (`FA`) clears it and `STI` (`FB`) sets it. For these two routines `IF` only needs to be stored and returned (all `0x79FB` exits end with `STI`, so post-call `IF=1`); actual maskable-interrupt delivery is not required to compute their results under a synchronous scripted device.
   - `STC` (`F9`) / `CLC` (`F8`) must update `CF`; `LOOPE` (`E1`) and `JCXZ` (`E3`) need the existing flag/counter semantics. Full interrupt-controller/PIC emulation (ports `0x20/0x21`, keyboard `0x60/0x61`) is only needed if the asynchronous ISR path itself is lifted; the `0x2EF8` call tree does not execute that ISR synchronously.

4. **Timing/calibration state**
   - `[0xA39E]` and `[0xA3A2]` are ordinary guest words but their *values* encode timing budgets. A scripted device plus the existing memory model is sufficient for `0x79FB`; lifting the calibration `0x79A8` additionally requires PIT channel 0 (`0x40/0x43`) behavior or an equivalent deterministic tick source.

5. **Determinism contract for tests**
   - Given guest memory (including `[0x86D2..0x86DE]`, `[0x03CC]`, `[0xA39E]`) and a fixed port-201 script (button nibble + axis transition schedule), the lifted `0x2EF8` must reproduce `AX/BX/CX/DX`, `CF`, `[0x86DC]`, `[0xA3A2]`, flags and the balanced stack. Without the scripted device the routine is genuinely nondeterministic (real RC timing) and cannot have a golden.

## 7. Explicit non-goals / traps

- The bytes at `0x7A44..0x7A5B` are an **unreferenced code-like/data island**, not a proven routine. No near `E8/E9`, short/long conditional branch, or aligned far pointer enters the range; the only branch into it is the internal `LOOP 0x7A59 -> 0x7A4F`. Its prologue `F7 F2` is `DIV DX` with `DX` used both as the high half of `DX:AX` and as the divisor, which always overflows (`#DE`) for `DX != 0` (and divides by zero for `DX == 0`), so it cannot be normal executed 16-bit code. The bytes at `0x7A5C` begin an ascending little-endian word table. The `F7 26 9E A3` encoding at `0x7A49` is therefore **not** counted as an executed read of `0xA39E`. The verifier pins this classification (`unreferenced_island_7A44`, including the empty external-xref set).
- `0x86DE` is **not** a second joystick word: it is the keyboard/input mask (ISR + input queue) that Candidate A ORs into the joystick word.
- The `0x2EF8` caller ignores the timeout carry from `0x79FB`; only the init caller at `0x2A5E` branches on `CF`.
- This task adds **no opcode to the Rust decoder and no device simulation to codegen**. The existing fail-fast for unresolved `CALL rel16` stays in place; `allow_call_failfast_stub` remains a harness-only blocked path.

## 8. Future implementation order (recommendation only)

1. Add `IF` and I/O hooks to the runtime ABI and the C/AArch64 emitters' state layout (with synchronized layout tests).
2. Add decoder/IR/lowering for `IN/OUT` (DX and imm8), `CLI/STI/STC/CLC`, `LOOPE`, `JCXZ`; keep unknown opcodes rejected.
3. Implement the scripted gameport-201 device (and, separately, a PIT device if `0x79A8` is lifted).
4. Lift `0x79FB` and `0x2EF8` **together**, with differential tests driven by fixed port scripts and the pinned global family; only then reconsider unblocking the Candidate A ZF==0 path.
5. The ZF==1 path remains the only Candidate A path executable under the current contract (it skips `0x2EF8` entirely).
