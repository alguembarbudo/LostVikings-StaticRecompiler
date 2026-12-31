# LV1 CALL `0x2EF8` / port `0x201` device contract

Status: **static contract specified; phase-1 scripted I/O and IF/shadow helpers exist in `feat/port201-device-runtime`, but are not integrated with IR/codegen or the callee**. The ZF==0 path remains blocked/fail-fast.

## Evidence (machine-verified)

- Binary: `VIKINGS.EXE`, SHA-256 `7EB81EC3C39BD96145671EC8616D48FBBC27C779485B61936DB38F962F79B21B` (read-only).
- Golden/verifier: `tests/golden/lv1_call_2ef8_port201.json`, `scripts/verify_lv1_call_2ef8_port201.py`.
- Verifies routine bytes/instructions/bounds for `0x2EF8..0x2F81` and `0x79FB..0x7A43`, callsite `0x235D -> 0x2EF8` (ret `0x2360`), nested call `0x2F37 -> 0x79FB`, port `0x201` I/O, `CLI/STI/STC`, and DS globals.

## Routine summary

### `0x2EF8..0x2F81` (caller-visible joystick/button sampling)
- `MOV word [DS:0x86DC], 0`
- `TEST word [DS:0x86DA], 0xFFFF`; `JE 0x2F6A` (no-joystick path skips port/call)
- `MOV DX,0x0201`; `IN AL,DX`; `NOT AX`; test bits 0x10/0x20/0x40/0x80 and OR corresponding button bits into `[DS:0x86DC]` (`0x8000/0x4000/0x0040/0x0080`).
- `CALL 0x79FB` (axis/timing probe, port 0x201).
- Compare returned `AX` with `[DS:0x86D2]`/`[DS:0x86D4]` and `BX` with `[DS:0x86D6]`/`[DS:0x86D8]`; OR threshold bits `0x0100/0x0200/0x0400/0x0800` into `[DS:0x86DC]`.
- Tail: if `[DS:0x03CC] == 0x8000` and `[DS:0x86DC] != 0`, set `[DS:0x86DC] = 0xFFFF`; then `RET`.

### `0x79FB..0x7A43` (port 0x201 timing probe)
- Reads `CX = [DS:0xA39E]` (timeout budget), sets `DX=0x201`.
- `CLI` (`0x7A02`).
- `OUT DX,AL` (`0x7A03`) then reads port twice (`IN AL,DX` at `0x7A04/0x7A05`), `NOT AL`, `TEST AL,0x03`, `LOOPE 0x7A05` (wait for axis bits to clear / timeout via CX).
- `JCXZ 0x7A41` => timeout path.
- Stores `CX` to `[DS:0xA3A2]`, computes axis masks in `AH`, then loops `IN AL,DX` / `NOT AL` / `TEST AH,AL` / `LOOPE 0x7A19` measuring elapsed response.
- Return paths (all end with `STI; RET`):
  - `0x7A2B..0x7A31`: `AX=[A3A2], BX=CX, STI, RET`.
  - `0x7A32..0x7A38`: `AX=BX=[A3A2], STI, RET`.
  - `0x7A39..0x7A40`: `BX=[A3A2], AX=CX, STI, RET`.
  - `0x7A41..0x7A43`: timeout/error: `STC; STI; RET`.

## Runtime primitives now available (phase 1 only)

- `runtime/guest_io.h` provides a caller-owned `GuestIoState` scripted trace:
  - `guest_io_init_scripted` supplies the input bytes and optional expected ordered `IN`/`OUT` events.
  - `guest_io_in8(io, 0x0201, &value)` consumes one scripted read sample.
  - `guest_io_out8(io, 0x0201, value)` records/verifies one write.
  - Optional event logging and `guest_io_script_complete` enforce exact trace consumption.
  - Unsupported ports, missing samples, unexpected/mismatched events, and log overflow fail closed with explicit status.
- `runtime/guest_rt.h` appends `iflag` and `irq_shadow` after `error_code`; existing field offsets remain fixed through `error_code` (offset 34), with `iflag=36` and `irq_shadow=37`.
- `runtime/guest_irq.h` provides `guest_irq_cli`, `guest_irq_sti`, `guest_irq_instruction_retired`, and `guest_irq_maskable_allowed`. STI shadow requires the retirement hook after every instruction, including STI: the counter drops from 2 to 1 after STI retires and to 0 after the next instruction (RET) retires.
- These helpers are standalone runtime primitives; generated C/AArch64 does not invoke them. The scripted profile deliberately does not guess RC constants, CPU cycles, PIC state, pending IRQs, or actual interrupt delivery.

## What remains necessary before lifting the callee

1. Wire `IN`/`OUT` and `CLI`/`STI` instruction semantics into the guest execution contract and ensure the retirement hook runs exactly once per x86 instruction.
2. Add a deterministic instruction/timing model for the axis loops, or confine the initial model to explicit scripted traces and prove that the test harness drives every read.
3. Implement pending maskable-IRQ delivery at instruction boundaries; current `guest_irq_maskable_allowed` is only an eligibility query. NMI/fault semantics remain separate.
4. Add independent golden/differential tests for the complete `0x79FB` and `0x2EF8` routines, including all four returns, timeout, memory effects, flags, and stack behavior.

## Safe current stance

- Keep `CALL rel16` fail-fast by default.
- Keep `--allow-call-stub` as explicit harness-only blocked path.
- Only the ZF==1 (no-joystick) Candidate A path is executable under the current codegen contract.
- Do **not** describe phase 1 as a complete gameport model or as support for executing `0x2EF8`. Lift `0x79FB` and `0x2EF8` together only after the gates above pass.
