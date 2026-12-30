# Architecture (initial)

## Components
1. **Binary intake / loader** (`recomp-binary`)
   - MZ loader (relocations/segments/entry)
   - DOS/4G + LE loader (objects/pages/fixups/entry)
   - PE32 loader (sections/imports/relocs/entry)
2. **ISA frontends**
   - `recomp-isa-x86-16` (real-mode MZ / LV1 candidate)
   - `recomp-isa-x86-32` (LE protected-mode / PE32)
3. **IR** (`recomp-ir`)
   - Explicit CPU state: regs, flags (CF/PF/AF/ZF/SF/OF/DF/IF), EIP/CS:IP as relevant, memory model.
   - Explicit effects: memory, IO/INT/port, calls/returns, traps/unsupported.
4. **Lift/CFG** (`recomp-lift`)
   - Decode -> basic blocks -> CFG -> function boundaries (evidence-based).
   - Indirect control flow recorded as unresolved until proven.
5. **Backend ARM64** (`recomp-backend-aarch64`)
   - IR -> generated C/Rust/ASM (initially auditable) -> AArch64/Switch build.
6. **Runtime** (`recomp-runtime-switch` + platform HLE)
   - DOS/BIOS/INT services (LV1/LV2 DOS paths) as needed by evidence.
   - Win32 minimal HLE only if PE32 path selected.
7. **Validation** (`recomp-validate`)
   - Byte-level decode goldens, state traces, differential function harness.

## Frontend selection (evidence-driven)
- LV1 `VIKINGS.EXE`: MZ 16-bit first.
- LV2 `LOSTV.EXE`: DOS/4G + LE 32-bit (not real-mode pure).
- LV2 `LOSTV95.EXE`: PE32 Win32 32-bit.
Shared IR/backend only where semantics are preserved.

## Non-goals (now)
- No full-game recompilation claim.
- No emulation loop as main execution.
- No m2c source import into core.
