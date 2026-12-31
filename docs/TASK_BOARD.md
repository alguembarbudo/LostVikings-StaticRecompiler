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

### 1. Oráculo diferencial ZF==1 ampliado + integração — agente OpenCode (DeepSeek V4.1 Flash)
- Branch: `feat/guest-state-segmented-runtime` (worktree principal).
- Escopo: ampliar os testes diferenciais do caminho ZF==1 com vetores de fronteira/aleatórios determinísticos, manter a suíte e o pipeline verdes, revisar e integrar as branches dos demais agentes (sem tocar `main`) e consolidar este board/STATUS.
- Handoff: `docs/handoffs/opencode.md`.

### 2. Contrato de dispositivo para porta `0x201` / `IN`/`OUT`/`CLI`/`STI` do callee `0x2EF8` — agente ChatGPT (OpenAI)
- Branch: `agent/chatgpt-call-contract` (a partir da baseline acima).
- Escopo:
  - Produzir evidência verificável para as rotinas `0x2EF8..0x2F81` e `0x79FB..0x7A43` (áreas, instruções, portas, efeitos de memória/registradores/flags).
  - Criar/estender artefato golden + script de verificação estática (sem reutilizar o decoder Rust) que destaque `IN/OUT` na porta `0x0201`, `CLI/STI`, loops e acessos globais.
  - Especificar o modelo mínimo de dispositivo/estado (`guest_io_in8/out8`, `IF`, timing determinístico) necessário para futuramente tornar o `CALL rel16` implementável sem semântica falsa; **não** alterar o codegen para simular o callee como resolvido.
  - Documentar em `docs/CALL_CONTRACT_PORT_0x201.md` (ou equivalente), com limitações explícitas.
- Critério de pronto: script/golden executam contra o `VIKINGS.EXE` real e passam; `cargo test`/pipeline continuam verdes; handoff em `docs/handoffs/chatgpt.md`.

### 3. Auditoria da preservação de `DS` na cadeia de init até `CALL 0x2352` — agente Claude (Anthropic)
- Branch: `agent/claude-ds-init-audit` (a partir da baseline acima).
- Escopo:
  - Provar ou refutar que `DS = load_seg + 0x184E` no callsite `0x001E` (`CALL 0x2352`), auditando os routines chamados antes (`0x2948`, `0x2989`, `0x2AB8`, `0x7561`, `0x67FF`, `0x2CA3`, `0x08B8`, `0x1080`) e qualquer caminho/IRQ/interrupção que altere `DS` sem restaurar.
  - Registrar evidências por endereço de load, bytes e efeito; apontar rotinas que usam `push ds/pop ds` ou far calls que possam mudar `DS`.
  - Se possível, adicionar script/verificador/golden reproduzível (sem reutilizar o decoder Rust) e atualizar `docs/MZ_LOAD_MAP_LV1.md` ou criar `docs/DS_INIT_AUDIT_LV1.md`.
  - Não alterar semântica do codegen; apenas evidência/documentação/verificação.
- Critério de pronto: documento com conclusão clara (provado/refutado/parcial) + evidências e testes; `cargo test`/pipeline verdes; handoff em `docs/handoffs/claude.md`.

## Próxima consolidação (OpenCode)

1. Revisar commits das branches `agent/*`.
2. Integrar na branch de integração o que passar nos testes (sem tocar `main`).
3. Atualizar este board, `docs/STATUS.md` e o PR #3.
