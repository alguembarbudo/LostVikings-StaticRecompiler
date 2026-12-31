# Handoff — agente ChatGPT (CALL 0x2EF8 / porta 0x201)

## Task 2 — Contrato de dispositivo para porta `0x201` / `IN`/`OUT`/`CLI`/`STI`
- Branch: `agent/chatgpt-call-contract` (worktree local `.../LostVikings-StaticRecompiler-agents/chatgpt`)
- Status: concluído (contrato/especificação + evidência verificável; implementação **não** desbloqueada).

## O que foi feito
- Golden + verificador Python independente (`tests/golden/lv1_call_2ef8_port201.json`, `scripts/verify_lv1_call_2ef8_port201.py`):
  - valida bytes/instruções/limites das rotinas `0x2EF8..0x2F81` (38 instruções) e `0x79FB..0x7A43` (38 instruções) contra o `VIKINGS.EXE` real;
  - confirma callsite `0x235D -> 0x2EF8` (ret `0x2360`) e nested call `0x2F37 -> 0x79FB`;
  - confirma `IN AL,DX` em `0x2F09,0x7A04,0x7A05,0x7A19`, `OUT DX,AL` em `0x7A03`, `DX=0x201` carregado em `0x2F06,0x79FF`;
  - confirma `CLI` em `0x7A02`, `STI` em `0x7A30,0x7A37,0x7A3F,0x7A42`, `STC` em `0x7A41`; todos os retornos de `0x79FB` terminam em `STI;RET` e o caminho de timeout é `STC;STI;RET` (`0x7A41..0x7A43`);
  - confirma acessos globais DS: `0x2EF8` lê `86DA/86D2/86D4/86D6/86D8/86DC/03CC` e escreve `86DC`; `0x79FB` lê `A39E/A3A2` e escreve `A3A2`.
- `docs/CALL_CONTRACT_PORT_0x201.md`: especifica o modelo mínimo necessário para implementação futura (hooks `guest_io_in8/out8`, estado de porta 0x201/latch/temporização determinística, flag `IF` com `CLI/STI`, `STC` no timeout, semântica de loops) e por que não está implementado.
- `scripts/build_and_test.ps1`: hook opcional sob `LV1_EXE` para rodar o verificador do contrato.

## Restrições respeitadas
- Sem alteração de codegen/runtime; `CALL rel16` permanece fail-fast por padrão.
- Sem merge/push/rebase/reset/clean/stash em `main`.
- Nenhum binário original versionado.

## Comandos/testes executados
- `python scripts/verify_lv1_call_2ef8_port201.py "C:\Games\Lost Vikings 1\VIKINGS.EXE"` -> `PORT201_CONTRACT_PASS`
- `cargo test` -> 14/14 passed (`candidate_a`), demais 0.
- `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/build_and_test.ps1` com `LV1_EXE` -> `ALL TESTS PASS`, `GUEST_RUNTIME_TESTS_PASS`, `AARCH64_OBJECTS_OK`, `GOLDEN_DECODE_PASS`, `MZ_MAP_PASS`, `PORT201_CONTRACT_PASS` (EXIT=0)

## Limitações / pendências
- Modelo de porta 0x201/IF/timing não implementado no runtime/IR; implementação futura exige device model determinístico + opcodes/hooks de I/O + testes diferenciais com timings scripted.
- `0x79FB` tem comportamento dependente de timing real de joystick; sem device model determinístico não é seguro promover a lifting.
- Callee permanece bloqueado no codegen (por design).
