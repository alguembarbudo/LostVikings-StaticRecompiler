# Port 0x201 deterministic device model — implementation plan

Status: **design/test plan only; no runtime or codegen change**. This document is a safe next step toward the audited `0x2EF8` callee. The call remains fail-fast until device semantics and differential evidence are implemented and reviewed.

## Scope boundary

Implement the gameport as a separate opt-in runtime component first, without lifting either routine and without changing generic `CALL rel16` behavior. The first milestone is a deterministic scripted device for tests—not a claim of cycle-accurate PC hardware emulation.

## Proposed state/API (future implementation)

- `GuestIoState`: device-owned state, independent of `GuestState`; contains port address, current sample index, scripted read samples, write/latch events, and a deterministic virtual-tick counter.
- `guest_io_in8(GuestState*, GuestIoState*, uint16_t port, uint8_t*)`: consumes exactly one scripted sample for port `0x0201`; unknown ports return an explicit unsupported-I/O error, never zero-filled success.
- `guest_io_out8(GuestState*, GuestIoState*, uint16_t port, uint8_t value)`: records write and advances the device model according to a selected profile.
- `GuestState.IF`: explicit interrupt-enable flag. `CLI` clears it; `STI` sets it and establishes a one-instruction interrupt shadow. The shadow must be represented separately from IF; it is not a general exception/NMI mask.
- All APIs return status and fail closed on null state, sample exhaustion, unsupported port, or invalid profile.

Do not insert these fields into IR solely to satisfy this callee. Keep device effects explicit at the runtime/IR boundary, consistent with the repository architecture.

## Device profiles

1. **Scripted trace (first milestone):** caller supplies a sequence of byte values returned by each IN and expected OUT events. This is fully deterministic and ideal for unit/differential tests.
2. **Abstract RC timing (later, opt-in):** define a documented tick unit and per-axis discharge thresholds; reads derive bits 0..3 from elapsed virtual ticks while preserving button bits 4..7. No host wall-clock timing or nondeterministic polling.
3. **Hardware-compatibility claim (not approved):** only after a source-backed model of original PC gameport behavior and a comparison corpus. The abstract profile must not be described as cycle-accurate.

## Required tests before lifting 0x79FB / 0x2EF8

- I/O sequence matches golden: `OUT DX,AL`, reads at `0x7A04/05`, then loop reads at `0x7A19`.
- `LOOPE`/CX timeout boundaries at CX=0, 1, 2, and wrap-sensitive values; scripted exhaustion fails explicitly.
- All four return paths produce the audited AX/BX/CX/CF results and execute `STI;RET`; timeout executes `STC;STI;RET`.
- IF transition and STI shadow: CLI => IF=0; STI => IF=1 + shadow; RET completes while shadow is active; pending maskable IRQ may be delivered only at the return boundary before the caller's next instruction. NMI/fault behavior is outside this model.
- Stack balance and guest memory writes at `DS:0xA3A2` and `DS:0x86DC` are differential-checked against an independent reference.
- Every failure mode is tested: unsupported port, exhausted script, missing device, invalid timing profile.

## Acceptance gate

Before codegen is allowed to emit this callee:
1. Implement runtime device and IF/shadow semantics behind tests, without relaxing unresolved-call fail-fast.
2. Add independent golden vectors for the nested routine and top-level caller using scripted traces.
3. Run host differential tests and existing full pipeline against the real executable supplied by `LV1_EXE`.
4. Review a trace showing exact port reads/writes, tick/sample consumption, flag transitions, memory write-set, and stack/IP behavior.
5. Only then make a separate, explicitly reviewed change that lifts `0x79FB` and `0x2EF8` together. This plan itself does not authorize that change.

## Current evidence and blockers

The static byte/instruction contract is in `docs/CALL_CONTRACT_PORT_0x201.md` and is checked by `scripts/verify_lv1_call_2ef8_port201.py` against the read-only original executable. Static evidence does not specify real hardware analog thresholds or interrupt-controller delivery. Those remain open and must not be filled with guessed values.
