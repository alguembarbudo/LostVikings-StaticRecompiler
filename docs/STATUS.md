# Status (execução)

## Atual — integração `feat/guest-state-segmented-runtime` / PR #3
- Runtime guest segmentado (`GuestState` + helpers de memória real-mode 20-bit) integrado ao codegen C e ao emitter AArch64.
- `CALL rel16` para `0x2EF8` continua **bloqueado por padrão** (fail-fast); `allow_call_failfast_stub` gera apenas caminho bloqueado de harness.
- Contrato estático do callee `0x2EF8` + golden/verificador independente confirma `IN/OUT` porta `0x201`, `CLI/STI/STC`, nested call `0x79FB` e acessos DS. O modelo completo de hardware/temporização/IRQ continua não implementado.
- **Protótipo isolado em branch separada**: `feat/port201-device-runtime` adiciona trace scripted em `runtime/guest_io.h`, IF + interrupt shadow em `runtime/guest_irq.h`, campos anexados em `GuestState` sem deslocar offsets antigos, e `tests/runtime/test_guest_io.c`. Ainda não integrado ao PR #3, IR ou codegen.
- Contrato de entrada/saída do caminho ZF==1 do Candidate A documentado e testado (`docs/CANDIDATE_A_INPUT_CONTRACT.md`).
- Golden decode independente + verificador Python; mapa MZ/relocação + evidência de DGROUP; auditoria DS init-chain **parcial/forte**, com prova total pendente para far-callees/callbacks/IRQ.

## Validação

- Baseline anteriormente reportada pelo mantenedor: `cargo test` 14/14 e `scripts/build_and_test.ps1` com `LV1_EXE` -> `ALL TESTS PASS`, incluindo `DS_INIT_AUDIT_PASS` e `PORT201_CONTRACT_PASS`.
- Novo teste de runtime scripted foi executado neste trabalho num harness C isolado com GCC e Clang (incluindo GCC ASan/UBSan); não foi executado o pipeline PowerShell do repositório nem a compilação devkitA64 nesta sessão.

## Limitações e pendências

- Não há perfil de descarga RC, contador de ciclos de CPU, PIC/IRQ pendente ou entrega efetiva de interrupções.
- Helpers scripted não estão ligados ao IR/codegen nem às rotinas `0x79FB`/`0x2EF8`.
- Sem empacotamento NRO/Switch; compilação de objetos AArch64 não equivale a link/runtime completo.
- `DS` no callsite tem evidência forte mas parcial; far-callees/callbacks/IRQ continuam sem prova total.
- `main` permanece intocada; nenhum executável original, ROM, DAT ou binário gerado é versionado.
