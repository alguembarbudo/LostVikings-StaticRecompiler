# Roadmap

## Phase 0 ? Audit (current)
- [x] Confirm local LV1/LV2 candidate binaries (hash/header).
- [ ] LV1 MZ: full reloc/segment/load-image map.
- [ ] LV2 DOS4G/LE: full object/fixup/page-map/entry analysis.
- [ ] LV2 PE32: full import/reloc/.text map.
- [ ] Select first small function (LV1 preferred) with provable bounds + oracle.

## Phase 1 ? PoC (first real static recompilation)
- [ ] Decode bytes of selected function.
- [ ] Lift to IR.
- [ ] Emit ARM64 (or C->AArch64).
- [ ] Run natively; compare state/result vs oracle.

## Phase 2 ? Expand
- [ ] More functions / control flow.
- [ ] Runtime services needed by selected path.
- [ ] LV2 frontend decision (LE DOS4G vs PE32) based on evidence/cost.
