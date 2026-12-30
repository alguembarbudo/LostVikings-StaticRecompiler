# LostVikings-StaticRecompiler

Static recompilation (AOT) research/engineering workspace for running original **The Lost Vikings** PC binaries on **Nintendo Switch (ARM64)**.

## Goal
Recompile original machine code to native ARM64 (static recompilation), with a compatibility runtime.
**Not** CPU emulation/interpreter as the main execution mechanism, and **not** the existing C/C++ source-port build path.

## Scope separation (strict)
- **This repo (Static Recompiler):** binary loader/format analysis, ISA frontends, IR, CFG/analysis, ARM64 backend, Switch compatibility runtime, differential validation.
- **Builder (separate):** product/UI/build/packaging orchestration (LostVikingsNXBuilder). Reusable infra only by explicit interface.
- **Existing ports/RE projects (separate):** akaWolf/LostVikings (m2c/C++ port) and lost-vikings-2-nx hand-built work are references/oracles, not the recompiler core.

## Current status (2026-12-30, read-only audit)
- LV1 `VIKINGS.EXE` (local original): MZ DOS 16-bit candidate, 142224 B, MD5 `8807a952565c13e428988d87021095c8` (matches public reference), SHA-256 `7EB81EC3C39BD96145671EC8616D48FBBC27C779485B61936DB38F962F79B21B`. Entry `CS:IP=0000:0000`, 93 relocations. **Best first PoC target**.
- LV2 `LOSTV.EXE` (local original): MZ stub + DOS/4G (Rational Systems) + **LE 32-bit payload** @0x28FEC; LE entry obj1 `EIP=0xE24C`; 32-bit protected-mode path.
- LV2 `LOSTV95.EXE` (local original): PE32 i386 Win32 GUI, entry RVA 0x56C00, image base 0x400000, imports include DDRAW/WINMM/DSOUND/USER32/GDI32/KERNEL32.
- LV1 `DATA.DAT` provenance mismatch vs references (recorded; not blocking static code analysis).

## Rules
- No original game binaries/assets committed.
- Evidence-first: hashes, offsets, bytes, format fields, confidence level.
- No lifter/codegen claim without a verifiable function-level PoC trace.
- Do not mix m2c/source-port code into the recompiler core.

## Docs
- `docs/ARCHITECTURE.md`
- `docs/AUDIT_LV1_VIKINGS_EXE.md`
- `docs/AUDIT_LV2_LOSTV_EXE.md`
- `docs/AUDIT_LV2_LOSTV95_EXE.md`
- `docs/ROADMAP.md`
- `docs/EVIDENCE_POLICY.md`
