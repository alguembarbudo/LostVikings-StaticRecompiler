# Port 0x201 deterministic device model — implementation plan

Status: **phase 1 implemented as isolated runtime helpers on `feat/port201-device-runtime`; not connected to IR/codegen or either audited routine**. The ZF==0 path remains fail-fast.

## Scope boundary

This branch adds a deterministic scripted I/O test device and explicit IF/interrupt-shadow primitives. It deliberately does not lift `0x79FB` or `0x2EF8`, change generic `CALL rel16` behavior, or claim cycle-accurate PC gameport emulation.

## Implemented phase 1

- `runtime/guest_io.h`: caller-owned `GuestIoState`; scripted `IN` samples for port `0x0201`; optional exact ordered verification of `IN`/`OUT` events; optional event log; sticky errors for unsupported port, exhausted input, unexpected/mismatched event, log overflow, and incomplete trace. No allocation or host I/O.
- `runtime/guest_irq.h`: `guest_irq_cli`, `guest_irq_sti`, instruction-retirement shadow countdown, and a maskable-IRQ eligibility query. This does not implement a PIC/APIC, pending IRQ queue, or actual delivery.
- `runtime/guest_rt.h`: appended `GuestState.iflag` and `GuestState.irq_shadow` after `error_code`; existing AArch64-visible offsets through `error_code` remain unchanged (`error_code=34`, `iflag=36`, `irq_shadow=37`).
- `tests/runtime/test_guest_io.c`: deterministic I/O trace, event verification, fail-closed errors, and CLI/STI-shadow tests.
- `scripts/build_and_test.ps1`: host execution and AArch64 object compilation for the new runtime test.

The scripted profile accepts an explicit sequence of bytes for reads and can compare the full expected event sequence. It is deterministic by construction, but it does **not** infer axis discharge from elapsed CPU cycles. It does not model analog RC constants, wall-clock time, or original PC hardware timing.

## API contract

- `guest_io_init_scripted(...)` binds caller-owned sample, expected-event, and event-log buffers; no buffer is allocated or freed by the device.
- `guest_io_in8(io, 0x0201, &value)` consumes exactly one sample only after the event is accepted and logged.
- `guest_io_out8(io, 0x0201, value)` records one write and verifies it when an expected trace is enabled.
- The first I/O error is sticky. Unsupported ports, sample exhaustion, mismatches, extra events, and log overflow fail closed; they never synthesize a zero value.
- `guest_io_script_complete` rejects an unused input sample or unconsumed expected event.
- `guest_irq_cli` clears IF. `guest_irq_sti` sets IF and starts a two-retirement countdown. The retirement hook is called once for every retired x86 instruction, including STI itself: it leaves one count after STI retires and clears it after the following instruction (RET in the audited routine) retires. `guest_irq_maskable_allowed` is only an eligibility query at that boundary.

## Not implemented / later phases

1. **Instruction integration:** IR/lowering and generated C/AArch64 still do not emit or call these helpers for `IN`, `OUT`, `CLI`, or `STI`.
2. **Timing profile:** a later opt-in abstract RC profile needs an explicitly documented virtual-tick source, per-axis thresholds, and golden traces. No guessed thresholds are included here.
3. **Interrupt controller:** no pending IRQ source or interrupt delivery exists. NMI/fault semantics remain outside this helper.
4. **Callee oracle:** no independent lifted/reference execution vectors for `0x79FB` and `0x2EF8` exist yet.

## Required tests before lifting 0x79FB / 0x2EF8

- Exact I/O order matches golden traces: `OUT DX,AL`, reads at `0x7A04/05`, then loop reads at `0x7A19`.
- `LOOPE`/`JCXZ` boundaries at CX=0, 1, 2 and wrap-sensitive values are tested against the actual instruction semantics.
- All four `0x79FB` returns produce the audited AX/BX/CX/CF results and execute `STI;RET`; timeout executes `STC;STI;RET`.
- IF/shadow behavior is exercised in an instruction-step harness with a pending maskable IRQ; delivery occurs only at the return boundary after RET. NMI/faults are tested separately if/when modeled.
- Stack balance and writes at `DS:0xA3A2` and `DS:0x86DC` are differential-checked against an independent reference.
- Missing device, unsupported port, exhausted trace, output mismatch, and incomplete trace all fail closed.

## Acceptance gate

Before codegen is allowed to emit this callee:
1. Connect instruction semantics to the runtime helpers without relaxing unresolved-call fail-fast.
2. Implement and document deterministic device timing, or use scripted traces for an explicitly bounded test-only profile.
3. Add independent golden vectors for the nested routine and top-level caller using scripted traces.
4. Run host differential tests and the full pipeline against the real executable supplied by `LV1_EXE`.
5. Review a trace showing exact port reads/writes, sample/tick consumption, flag transitions, memory write-set, and stack/IP behavior.
6. Only then make a separate, explicitly reviewed change that lifts `0x79FB` and `0x2EF8` together.

## Current evidence and blockers

The static byte/instruction contract is in `docs/CALL_CONTRACT_PORT_0x201.md` and is checked by `scripts/verify_lv1_call_2ef8_port201.py` against the read-only original executable. The phase-1 helpers are isolated and have not been executed by generated guest code. The original hardware timing and interrupt-controller behavior remain open; do not fill them with guessed values.
