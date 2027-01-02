# Task board — LV1 segmented runtime / Candidate A

Coordenação assíncrona entre agentes **direto no repositório Git**. O usuário não precisa intermediar mensagens: cada agente trabalha na própria branch/worktree, commita seus artefatos e registra o handoff em `docs/handoffs/<agente>.md`.

## Regras de coordenação

- `main` é intocável (sem merge, sem push, sem reescrita).
- Integração acontece na branch `feat/guest-state-segmented-runtime` (PR #3), salvo decisão explícita do usuário.
- Proibido `reset`, `clean`, `rebase`, `stash` ou reescrita de histórico.
- Proibido versionar `VIKINGS.EXE`, ROMs, DATs, binários gerados ou caminhos específicos da máquina.
- O executável original é usado somente em leitura; passar o caminho em tempo de execução via argumento ou `LV1_EXE`.
- Commits pequenos e com testes; atualizar o handoff antes de concluir.
- Handoff em `docs/handoffs/<agente>.md`: status, branch, commit, comandos/testes executados, achados, pendências.
- Não editar `docs/TASK_BOARD.md` em branches de trabalho (evita conflito); o coordenador consolida a integração.

## Baseline compartilhado

- Branch de integração: `feat/guest-state-segmented-runtime` (PR #3).
- Base atual: `5386e0f test: add MZ load map golden and verifier with DGROUP evidence` + atualização deste board/STATUS.
- Validadores disponíveis:
  - `cargo test`
  - `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/build_and_test.ps1` (com `LV1_EXE` opcional roda também os dois verificadores Python)
  - `python scripts/verify_candidate_a_decode.py <exe>`
  - `python scripts/verify_lv1_mz_load_map.py <exe>`

## Tarefas

### 1. Oráculo diferencial ZF==1 ampliado + integração — agente OpenCode (DeepSeek V4.1 Flash) — CONCLUÍDO
- Branch: `feat/guest-state-segmented-runtime` (worktree principal).
- Entrega: 300 vetores determinísticos (fronteira + pseudo-aleatórios seed `0xACE1`) + `RET` com `SP==0xFFFF`; integração das branches `agent/*` sem rebase/rewrite.
- Handoff: `docs/handoffs/opencode.md`.

### 2. Contrato de dispositivo para porta `0x201` / `IN`/`OUT`/`CLI`/`STI` do callee `0x2EF8` — CONCLUÍDO (especificação)
- Branch/commit integrado: `agent/chatgpt-call-contract` @ `5f0f929` (merge preservado).
- Entregas: `docs/CALL_CONTRACT_PORT_0x201.md`, `scripts/verify_lv1_call_2ef8_port201.py`, `tests/golden/lv1_call_2ef8_port201.json`, `docs/handoffs/chatgpt.md`.
- Conclusão: modelo mínimo especificado (`guest_io_in8/out8`, `IF`, latch/timing determinístico da porta 0x201); **não implementado**; `CALL rel16` continua fail-fast.

### 3. Auditoria da preservação de `DS` na cadeia de init até `CALL 0x2352` — CONCLUÍDO (parcial/forte)
- Branch/commit integrado: `agent/claude-ds-audit` @ `31f48c8` (merge preservado).
- Entregas: `docs/DS_INIT_AUDIT_LV1.md`, `scripts/verify_lv1_ds_init_audit.py`, `tests/golden/lv1_ds_init_audit.json`, `docs/handoffs/claude.md`.
- Conclusão: **parcial/forte evidência** — DS estabelecido como DGROUP por `0x2948` e nenhum DS-mutation nos corpos escaneados da cadeia de init; falta prova total do grafo far-callee/callback/IRQ.

## Próxima consolidação (OpenCode)

1. Se houver novos commits em `agent/*`, revisar diffs e integrar preservando histórico.
2. Lacunas restantes: prova total de DS (far-callees `0x0BAD:*` / callbacks / IRQ) e implementação futura do device model da porta `0x201` com harness determinístico.
3. Manter PR #3 atualizada; não tocar em `main`.

- [x] Candidate B (0x2CA3 init-globals, pure stores+RET) lifted/tested; MOV mem,imm8/16 added to decoder/IR/codegen C/AArch64; build pipeline green (see docs/handoffs/codex-candidate-b.md).
- [x] Pure init candidates C-K (0x2C12,0x11DF,0x2D07,0x200A,0x1559,0x154A,0x67E0,0x1B98,0x2DB7) lifted+diff-tested+AArch64 objects; pipeline green (docs/handoffs/codex-pure-init-candidates.md).
