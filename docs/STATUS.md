# Status (execução)

## Atual — branch `feat/guest-state-segmented-runtime` / PR #3
- Runtime guest segmentado (`GuestState` + helpers de memória real-mode 20-bit) integrado ao codegen C e ao emitter AArch64.
- `CALL rel16` para `0x2EF8` continua **bloqueado por padrão** (fail-fast); `allow_call_failfast_stub` gera apenas caminho bloqueado de harness.
- Contrato do callee `0x2EF8` auditado estaticamente: `IN/OUT` na porta `0x201`, `CLI/STI`, loops de timing e chamada aninhada `0x79FB` -> não lifting no modelo atual (`docs/CALLEE_CONTRACT_LV1_0x2EF8.md`).
- Contrato de entrada/saída do caminho ZF==1 do Candidate A documentado e testado (`docs/CANDIDATE_A_INPUT_CONTRACT.md`).
- Golden decode independente + verificador Python (`scripts/verify_candidate_a_decode.py`, `tests/golden/candidate_a_decode.json`).
- Mapa MZ/relocação + evidência de `DGROUP = load_seg + 0x184E` (`scripts/verify_lv1_mz_load_map.py`, `tests/golden/lv1_mz_load_map.json`, `docs/MZ_LOAD_MAP_LV1.md`).
- Validação local: `cargo test` 14/14; `scripts/build_and_test.ps1` -> `ALL TESTS PASS`, `GUEST_RUNTIME_TESTS_PASS`, `AARCH64_OBJECTS_OK`; com `LV1_EXE` definido -> `GOLDEN_DECODE_PASS`, `MZ_MAP_PASS`.

## Em andamento (ver `docs/TASK_BOARD.md`)
- Auditoria de preservação de `DS` na cadeia de init até `CALL 0x2352` (agente Claude).
- Contrato/modelo de dispositivo para porta `0x201` e instruções `IN/OUT/CLI/STI` do callee `0x2EF8` (agente ChatGPT).
- Oráculo diferencial ZF==1 ampliado (vetores de fronteira/aleatórios) e integração das branches dos agentes (OpenCode).

## Limitações
- `main` não foi alterada; nenhum executável original, ROM, DAT ou binário gerado é versionado.
- Sem empacotamento NRO/Switch; compilação de objetos AArch64 não equivale a link/runtime completo.
- A20 fixo em wrap de 20 bits.
- `DS` no callsite ainda depende de prova formal da cadeia de init (tarefa em andamento).
