# Handoff — agente OpenCode (DeepSeek V4.1 Flash)

## Tarefa 1 — Oráculo diferencial ZF==1 ampliado + integração
- Branch: `feat/guest-state-segmented-runtime` (worktree principal, PR #3).
- Status: concluído (aguardando integração das branches `agent/chatgpt-call-contract` e `agent/claude-ds-audit` quando os agentes terminarem).

### O que foi feito
- `tests/differential/test_candidate_a.c`:
  - `test_random_and_boundary_vectors()`: 300 vetores determinísticos (120 combinações de fronteira + 180 pseudo-aleatórios via xorshift16), comparando o AOT contra o oráculo de referência independente e contra a forma fechada esperada (AX, IP, SP, flags ZF/SF/PF/CF/OF/AF_undefined, escrita exata em `DS:03B6..03BB`, `DS:86DC` intocado). Inclui checagem de aliasing entre o topo da pilha de RET e os endereços de dados, com seed fixa `0xACE1`.
  - `test_ret_stack_pointer_wrap()`: RET near com `SP==0xFFFF` (palavra de retorno dividida entre `SS:0xFFFF` e `SS:0x0000`, SP resultante `0x0001`).
  - Casos de entrada com lixo em AX/BX/flags iniciais no caminho ZF==1.
- `docs/TASK_BOARD.md`, `docs/STATUS.md`, `docs/handoffs/` criados para coordenação assíncrona entre agentes via repositório.

### Validação executada
- `cargo test` -> 14/14 passed.
- `scripts/build_and_test.ps1` com `LV1_EXE="C:\Games\Lost Vikings 1\VIKINGS.EXE"`:
  - `ALL TESTS PASS` (300 casos random/boundary + ret wrap + todos os casos originais)
  - `GUEST_RUNTIME_TESTS_PASS`
  - `AARCH64_OBJECTS_OK`
  - `GOLDEN_DECODE_PASS`
  - `MZ_MAP_PASS`

### Pendências
- Integrar os commits das branches `agent/chatgpt-call-contract` e `agent/claude-ds-audit` após a conclusão dos agentes e revisar/rodar a suíte novamente.
- `CALL rel16` callee `0x2EF8` continua fail-fast/stub; contrato de dispositivo (porta `0x201`, `IF`, timing) está sendo levantado pelo agente ChatGPT.
- Auditoria de preservação de `DS` no callsite `0x001E` está sendo feita pelo agente Claude.
- `main` intocada; sem binários originais no repositório.
