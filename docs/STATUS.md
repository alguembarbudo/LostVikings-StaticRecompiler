# Status (execu??o)

## Atual ? branch `feat/guest-state-segmented-runtime` / PR #3
- Discovery real (`cargo run -q -p lv1-static-recomp -- discover --exe <VIKINGS.EXE>`, entry MZ 0000:0000): **11501 instru??es / 33360 bytes cobertos / 15962 edges / 0 decode failures / 34 overlaps / 0 unresolved_indirect** no grafo alcan?ado. Os 11 `CALL FAR imm16:imm16` constantes foram resolvidos por evid?ncia (`seg*16+off` no m?dulo MZ) e os indiretos din?micos alcan?ados foram enumerados por tabelas DGROUP evidenciadas (akawolf + DS-init/MZ) com valida??o decode?vel/cap; isso **n?o** prova grafo completo do programa.
- Runtime guest segmentado (`GuestState` + helpers de mem?ria real-mode 20-bit) integrado ao codegen C e ao emitter AArch64.
- `CALL rel16` para `0x2EF8` continua **bloqueado por padr?o** (fail-fast); `allow_call_failfast_stub` gera apenas caminho bloqueado de harness.
- **IR/codegen: `CLI/STI/CLC/STC` + hook de aposentadoria por instru??o** (fase 2 parcial): decoder/IR/C/AArch64 emitem `guest_irq_cli/sti` e `guest_irq_instruction_retired` (no-op quando shadow=0). Teste `tests/differential/test_candidate_flags.c` (FLAGS_PASS) valida IF/shadow/CF/RET; runtime helper phase 1 permanece isolado para IN/OUT (ainda n?o ligados ao IR).
- **IR/codegen: suporte reg16 gen?rico (AX/CX/DX/BX/SI/DI/BP/SP)** para `MOV r16,imm16`, `MOV r16,[disp16]`, `MOV [disp16],r16`, `MOV r16,r16` (AX mant?m fast-path; demais via campos do GuestState). Teste `tests/differential/test_candidate_regs.c` (REGS_PASS).
- **IR/codegen: AL/AH + IN/OUT (porta 0x201) ligados no C**: `MOV r8,r8` (AH/AL), `TEST AL,imm8` / `TEST r8,imm8` / `TEST r8,r8`, `AND AL,imm8`, `XOR r8,imm8`, `NOT r8`, `IN AL,DX`, `OUT DX,AL`. C codegen usa `guest_io_in8/out8` (fail-closed, scripted) + hook de aposentadoria; `GuestState.io` (ponteiro opcional) anexado ao fim do estado (sem quebrar offsets existentes). Emitter AArch64 suporta AL/AH ALU/TEST/MOV e faz fail-fast expl?cito para IN/OUT (caminho C ? o validado). Teste `tests/differential/test_candidate_io.c` (IO_PASS).

- **Candidate 0x79FB (joystick port 0x201 probe) levantado com I/O scripted** (`0x79FB..0x7A43`, bytes do exe, `candidate_79fb`). Slice real decodificado/lowered: `MOV CX,[A39E]`, `OUT/IN DX,AL`, `NOT AL`, `TEST AL,imm8`, `LOOPE`, `JCXZ`, `MOV [A3A2],CX`, `AND AL,imm8`, `MOV AH,AL`, `XOR AH,imm8`, `TEST AH,AL`, `CLC`, `TEST AH,imm8`, `JZ/JNE`, `MOV AX/BX/CX/[A3A2]`, `STI/RET`, `STC`. Teste diferencial scripted (`tests/differential/test_candidate_79fb.c`, `79FB_PASS`): sa?da normal (LOOPE/segunda volta) e timeout (JCXZ). **Sem timing RC/ciclos/PIC/IRQ delivery real**; apenas trace scripted de porta. AArch64: C compilado; asm emitter fail-fast em IN/OUT (honesto).
- **Candidate B (0x2CA3..0x2CE3, init-globals)**: 12 stores imediatos (8/16-bit) + `RET`, sem branch/call/port. Decoder/IR/codegen C/AArch64 estendidos com `MOV [disp16], imm8/imm16` (store imediato). Teste diferencial C (`tests/differential/test_candidate_b.c`) prova valores, write-set exato (20 bytes DS), preserva??o de AX/flags, RET SS:SP e DS/SS n?o-zero. Integrado no `scripts/build_and_test.ps1` e no objeto AArch64.
- **Candidates C-K (init-globals/copy puros, sem branch/call/port/INT)**: C `0x2C12..0x2CA2` (24 word stores+RET), D `0x11DF..0x1203` (6 byte + 1 word + RET), E `0x2D07..0x2D2B` (6 word + RET), F `0x200A..0x201C` (3 word + RET), G `0x1559..0x1568` (`MOV [disp],AX` + 2 word stores + RET), H `0x154A..0x1568` (3 c?pias mem->mem via AX + 2 stores + RET), I `0x67E0..0x67FE` (imm + c?pias mem via AX + RET), J `0x1B98..0x1BA4` (2 c?pias via AX + RET), K `0x2DB7..0x2DC3` (c?pia via AX + imm store + RET). Rust tests (`tests/candidate_pure_init.rs`) + diferencial C (`tests/differential/test_candidate_pure_init.c`, `PURE_INIT_PASS`) + objetos AArch64 no pipeline.
- Contrato est?tico do callee `0x2EF8` + golden/verificador independente (`docs/CALLEE_CONTRACT_LV1_0x2EF8.md`, `docs/CALL_CONTRACT_PORT_0x201.md`, `scripts/verify_lv1_call_2ef8_port201.py`, `tests/golden/lv1_call_2ef8_port201.json`): confirma `IN/OUT` porta `0x201`, `CLI/STI/STC`, nested call `0x79FB` e acessos DS. Modelo completo de hardware/temporiza??o/IRQ continua n?o implementado.
- **Fase 1 runtime port 0x201 (isolada, sem codegen/IR)** integrada no PR #3: `runtime/guest_io.h` (trace scripted de `IN`/`OUT` porta `0x201`, verifica??o de sequ?ncia, fail-closed), `runtime/guest_irq.h` (`CLI`/`STI` + shadow por aposentadoria de instru??o), `GuestState.iflag/irq_shadow` anexados ap?s `error_code` (offsets antigos preservados; `iflag=36`, `irq_shadow=37`), `tests/runtime/test_guest_io.c`.
- Contrato de entrada/sa?da do caminho ZF==1 do Candidate A documentado e testado (`docs/CANDIDATE_A_INPUT_CONTRACT.md`).
- Golden decode independente + verificador Python; mapa MZ/reloca??o + evid?ncia de DGROUP.
- Auditoria DS init-chain (`docs/DS_INIT_AUDIT_LV1.md`, verificador/golden): **conclus?o parcial/forte** ? DS estabelecido por `0x2948`; corpos init escaneados sem muta??o de DS; janela `0x0BAD:*` (`0xBAD0..0xCAD0`) com push/pop DS balanceado. Prova total pendente para paths/callbacks/IRQ.

## Valida??o

- `cargo test`: 14/14 (`candidate_a`) + 4/4 (`candidate_b`).
- `scripts/build_and_test.ps1` com `LV1_EXE` (exe real, read-only): `ALL TESTS PASS` (Candidate A), `CANDIDATE_B_PASS`, `PURE_INIT_PASS` (C-K), `GUEST_RUNTIME_TESTS_PASS`, `GUEST_IO_TESTS_PASS` (host), `AARCH64_OBJECTS_OK` (inclui B-G), `GOLDEN_DECODE_PASS`, `MZ_MAP_PASS`, `DS_INIT_AUDIT_PASS`, `PORT201_CONTRACT_PASS`.

## Limita??es e pend?ncias

- N?o h? perfil de descarga RC, contador de ciclos de CPU, PIC/IRQ pendente ou entrega efetiva de interrup??es.
- Helpers scripted n?o est?o ligados ao IR/codegen nem ?s rotinas `0x79FB`/`0x2EF8`; `CALL 0x2EF8` segue fail-fast.
- `DS` no callsite tem evid?ncia forte mas parcial (far-callee/IRQ/path proof total pendente).
- Sem empacotamento NRO/Switch; `main` intocada; nenhum execut?vel original/ROM/DAT/bin?rio gerado versionado.
