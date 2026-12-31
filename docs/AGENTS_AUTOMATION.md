# Automação multi-agente (OpenCode / Ollama / Gemini / ChatGPT)

Objetivo: permitir que vários agentes trabalhem no mesmo projeto com pouca interferência humana, **sem conflitos** e sem semântica falsa. O mecanismo de coordenação é o **Git + testes**, não chat livre.

## Princípios

- `main` é intocável. Integração só em branch/PR com testes verdes.
- Uma tarefa = uma branch/worktree = um agente. Nunca dois agentes no mesmo arquivo crítico ao mesmo tempo.
- A prova é objetiva: `cargo test` + `scripts/build_and_test.ps1` (com `LV1_EXE` read-only quando aplicável).
- Sem "achar": timing/IRQ/porta 0x201/DS só vira suportado com evidência/teste; caso contrário fica bloqueado e documentado.
- Não versionar `VIKINGS.EXE`, ROMs, DATs, binários gerados, `out/`, ou caminhos de máquina.

## Papéis

- **Orquestrador** (script/humano/OpenCode): escolhe tarefa do board, cria worktree/branch, entrega prompt padrão ao worker, roda validação, integra.
- **Worker** (OpenCode, Ollama, Gemini, ChatGPT): executa **uma** tarefa delimitada, commita, escreve handoff, reporta comandos/resultados. Não faz merge em `main`.

## Fluxo (por tarefa)

1. **Selecionar tarefa** em `docs/TASK_BOARD.md` (ou criar item novo no board pelo orquestrador). Definir: objetivo, arquivos permitidos, proibidos, validação, critério de pronto.
2. **Claim/lock** (atômico via git):
   - criar `docs/locks/<tarefa>.lock` com: agente, data, branch, escopo/arquivos.
   - `git add docs/locks/<tarefa>.lock && git commit -m "chore: lock <tarefa>" && git push`
   - se o push falhar (conflito/outro lock), desistir dessa tarefa e pegar outra.
3. **Worktree isolado**:
   - `git worktree add ../wt-<tarefa> -b agent/<agente>-<tarefa> feat/guest-state-segmented-runtime`
   - trabalhar só dentro do worktree.
4. **Executar tarefa** (worker).
5. **Validar**:
   - `cargo test`
   - `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/build_and_test.ps1` (definir `LV1_EXE` localmente; não hardcodar caminho no repo)
6. **Handoff** em `docs/handoffs/<agente-ou-tarefa>.md`: status, branch, commit, comandos/testes, achados, limites, próximos passos.
7. **Push + PR/integração**:
   - push da branch `agent/*`; abrir PR para `feat/guest-state-segmented-runtime` (ou o orquestrador faz cherry-pick/merge preservando histórico).
   - remover `docs/locks/<tarefa>.lock` ao integrar/concluir.
8. **Atualizar board**: somente o orquestrador (ou um único agente designado) edita `docs/TASK_BOARD.md` para evitar conflito.

## Prompt padrão para worker

```text
Repo: <url>  Branch base: feat/guest-state-segmented-runtime (PR #3). NÃO toque em main.
Tarefa: <objetivo concreto>
Arquivos permitidos: <lista>
Proibido: rebase/reset/clean/stash/rewrite history; editar exe/ROM/DAT/assets; mudar GuestState offsets sem necessidade; fingir timing/IRQ/semântica não provada.
Validação obrigatória: `cargo test` e `scripts/build_and_test.ps1` com LV1_EXE read-only.
Entrega: commits pequenos + docs/handoffs/<nome>.md + atualização de docs/STATUS.md se o estado validado mudar.
Se algo não for comprovável, pare, documente o bloqueio e não implemente fallback silencioso.
```

## Evitando conflitos

- **Partição por área**: só um agente mexe em `decoder/ir/codegen` por vez; outro pode mexer em `docs/` ou `scripts/verify_*` sem sobrepor.
- **Arquivos de alto conflito** (serializar): `scripts/build_and_test.ps1`, `docs/STATUS.md`, `docs/TASK_BOARD.md`, `runtime/guest_rt.h`.
- **Merges pequenos e frequentes** para a branch de integração; revalidar após cada integração.
- **Sem refactors paralelos**: refactor grande = tarefa exclusiva.
- **Conflito detectado**: não resolver no escuro; re-rodar pipeline completo.

## "Conversarem sem interferência" (na prática)

- A conversa é assíncrona via artefatos: lock -> commit -> testes -> handoff -> PR.
- O orquestrador pode ser um script que:
  1. lê próxima tarefa livre (sem lock),
  2. cria worktree/lock,
  3. chama um worker (CLI do OpenCode / API do ChatGPT ou Gemini / modelo local via Ollama),
  4. exige `build_and_test.ps1` verde,
  5. faz push/PR e registra resultado.
- Humanos só entram em exceções: ambiguidade de requisito, decisão de produto, ou falha que exige escolha.

## Limites

- Agentes diferentes podem gerar código incompatível; o pipeline é o árbitro.
- Nem tudo é paralelizável (ISA/codegen compartilham arquivos). Prefira fila curta e tarefas verticais.
- Automação não substitui evidência: "compilar o jogo" completo continua bloqueado pelos itens de `docs/STATUS.md`.
