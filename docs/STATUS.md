# Status (execução)

## Atual — branch `feat/guest-state-segmented-runtime` / PR #3
- Runtime guest segmentado (`GuestState` + helpers de memória real-mode 20-bit) integrado ao codegen C e ao emitter AArch64.
- `CALL rel16` para `0x2EF8` continua **bloqueado por padrão** (fail-fast); `allow_call_failfast_stub` gera apenas caminho bloqueado de harness.
- Contrato do callee `0x2EF8` auditado estaticamente + golden/verificador independente (`docs/CALLEE_CONTRACT_LV1_0x2EF8.md`, `docs/CALL_CONTRACT_PORT_0x201.md`, `scripts/verify_lv1_call_2ef8_port201.py`, `tests/golden/lv1_call_2ef8_port201.json`): confirma `IN/OUT` porta `0x201`, `CLI/STI/STC` (todos os retornos de `0x79FB` com `STI;RET`; timeout com `STC;STI;RET`), nested call `0x79FB`, acessos DS (`86D2..86DE`, `03CC`, `A39E`, `A3A2`). Modelo de dispositivo/`IF`/timing especificado; **não implementado**.
- Contrato de entrada/saída do caminho ZF==1 do Candidate A documentado e testado (`docs/CANDIDATE_A_INPUT_CONTRACT.md`).
- Golden decode independente + verificador Python (`scripts/verify_candidate_a_decode.py`, `tests/golden/candidate_a_decode.json`).
- Mapa MZ/relocação + evidência de `DGROUP = load_seg + 0x184E` (`scripts/verify_lv1_mz_load_map.py`, `tests/golden/lv1_mz_load_map.json`, `docs/MZ_LOAD_MAP_LV1.md`).
- Auditoria DS init-chain (`docs/DS_INIT_AUDIT_LV1.md`, `scripts/verify_lv1_ds_init_audit.py`, `tests/golden/lv1_ds_init_audit.json`): **conclusão parcial/forte evidência** de que `DS` permanece `load_seg+0x184E` até `0x001E` (`CALL 0x2352`); prova total pendente para far-callees/callbacks/IRQ.
- Validação local: `cargo test` 14/14; `scripts/build_and_test.ps1` com `LV1_EXE` -> `ALL TESTS PASS`, `GUEST_RUNTIME_TESTS_PASS`, `AARCH64_OBJECTS_OK`, `GOLDEN_DECODE_PASS`, `MZ_MAP_PASS`, `DS_INIT_AUDIT_PASS`, `PORT201_CONTRACT_PASS`.

## Em andamento (ver `docs/TASK_BOARD.md`)
- Nenhuma tarefa de agente pendente; próximas lacunas são prova total de DS (far-callees/IRQ) e implementação futura do device model da porta `0x201` (somente após contrato + harness determinístico).

## Limitações
- `main` não foi alterada; nenhum executável original, ROM, DAT ou binário gerado é versionado.
- Sem empacotamento NRO/Switch; compilação de objetos AArch64 não equivale a link/runtime completo.
- A20 fixo em wrap de 20 bits.
- `DS` no callsite ainda depende de prova formal da cadeia de init (tarefa em andamento).
