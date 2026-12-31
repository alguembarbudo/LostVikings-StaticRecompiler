# LV1 CALL `0x2EF8` / port `0x201` device contract (specification only)

Status: **contract specified, not implemented**. The ZF==0 path remains blocked/fail-fast in codegen. This document defines the minimum deterministic device/state model that would be required before the `CALL rel16 0x235D -> 0x2EF8` path could be lifted honestly.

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
  - `0x7A2B..0x7A31`: `AX=[A3A2], BX=CX, STI, RET` (one axis finished first per mask path).
  - `0x7A32..0x7A38`: `AX=BX=[A3A2], STI, RET` (both finished).
  - `0x7A39..0x7A40`: `BX=[A3A2], AX=CX, STI, RET` (other axis finished first).
  - `0x7A41..0x7A43`: timeout/error: `STC; STI; RET` (no AX/BX result store).

## Minimum model required (future; not implemented)

To implement this without fake semantics, the runtime/IR boundary needs an explicit device model:

1. **I/O port hooks** (pure from CPU viewpoint, effectful in guest-device state):
   - `guest_io_in8(state, dev, port) -> u8` (for `IN AL,DX` / `IN AL,imm8`).
   - `guest_io_out8(state, dev, port, value)` (for `OUT DX,AL` / `OUT imm8,AL`).
   - Port `0x201` must be modeled as a Game Port / joystick latch device, not a normal memory location.

2. **Port 0x201 state (minimum):**
   - Button nibble as read by `IN AL,0x201`: bits 4..7 observed by this code (`0x10/0x20/0x40/0x80` after `NOT` -> button pressed). Bits 0..3 are axis timing bits (active until RC discharge threshold).
   - Axis latch state triggered by any write to `0x201` (`OUT DX,AL` at `0x7A03`): latches axis bits 0..3 high, then clears bit 0/1 as X/Y timers expire.
   - Deterministic timer source for axis discharge (tick/cycle counter). The routine is timing-sensitive (`LOOPE` loops depend on how many reads see bits still set).

3. **CPU flag/state for this routine:**
   - `IF` (interrupt flag) must exist in guest CPU state. `CLI` at `0x7A02` clears `IF` (so the precondition before each `STI` in this routine is `IF==0`).
   - All four `0x79FB` exits execute `STI;RET` (`0x7A30/31`, `0x7A37/38`, `0x7A3F/40`, `0x7A42/43`), so `IF==1` after the routine. But `STI` sets `IF=1` and **defers recognition of external maskable interrupts until after the next instruction completes**. Because the next instruction is always `RET`, the `RET` completes before a pending maskable IRQ can be delivered; delivery may occur at the return boundary, before the caller's next instruction. This is not a general block on non-maskable interrupts or faults/exceptions.
   - `STC` sets CF on the timeout path (`0x7A41..0x7A43`) before `STI;RET`.
   - `LOOPE` / `JCXZ` semantics as already in x86 model; no new opcode beyond I/O/IF flags.

4. **Determinism contract:**
   - A test harness must be able to supply fixed port-201 samples/timing (scripted device) so `AX/BX/CF/[0xA3A2]/[0x86DC]` are reproducible.
   - Without a scripted/deterministic device, the call is nondeterministic (real hardware timing) and cannot be used for differential golden tests.

## Why not implemented now

- Current IR/runtime model has no I/O-port abstraction (`IN`/`OUT`), no guest `IF`, and no device/timing state.
- The routine's result depends on external gameport state and timing loops; faking it would violate "no fake callee semantics".
- `CLI/STI` also imply interrupt-delivery semantics; for this routine we can model the flag bit, but full interrupt behavior is outside current scope.

## Safe current stance

- Keep `CALL rel16` fail-fast by default.
- Keep `--allow-call-stub` as explicit harness-only blocked path.
- Only the ZF==1 (no-joystick) Candidate A path is executable under the current contract.
- A future implementation should land as: device model + IR opcodes/runtime hooks for port I/O + IF flag + golden differential tests for scripted port-201 timings, then lift `0x2EF8` and `0x79FB` together.
