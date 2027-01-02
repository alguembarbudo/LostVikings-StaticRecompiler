# Automação local (quase grátis / sem cota)

> Não existe cloud "grátis e sem limites" de verdade (ChatGPT/Gemini têm cota/rate limit). O caminho sem cota é **local**.

## Opção mais livre (recomendada): local-only

1. Instale **Ollama** (local, grátis) e baixe um modelo de código que caiba na sua máquina.
2. (Opcional) Instale **OpenCode** CLI e configure provider = Ollama (local).
3. Use o loop:

```powershell
# cria lock + worktree + prompt (não mexe em main)
powershell -NoProfile -ExecutionPolicy Bypass -File scripts/agent_loop.ps1 `
  -Task "79fb-more-ops" `
  -Agent "ollama" `
  -Base "feat/guest-state-segmented-runtime" `
  -Goal "Implementar <slice> com prova" `
  -AllowedFiles "crates/lv1-static-recomp/src/*,tests/*,docs/*,scripts/*" `
  -WorkerCmd "ollama run <MODELO> < {PROMPT}"
```

- `WorkerCmd` é plugável. Exemplos:
  - Ollama: `ollama run qwen2.5-coder:7b < {PROMPT}` (local, sem cota; depende do hardware)
  - OpenCode: `opencode run --prompt-file {PROMPT}` (ajuste ao CLI real instalado)
  - Qualquer CLI: qualquer comando que leia `{PROMPT}` e edite o worktree `{WORKTREE}`

4. Depois do worker terminar, valide no worktree:
```powershell
cd ..\wt-ollama-79fb-more-ops
cargo test
$env:LV1_EXE="C:\Games\Lost Vikings 1\VIKINGS.EXE"  # local, read-only
powershell -NoProfile -ExecutionPolicy Bypass -File scripts/build_and_test.ps1
```
5. Commit/push/PR (nunca `main`):
```powershell
git push -u origin agent/ollama-79fb-more-ops
# abrir PR para feat/guest-state-segmented-runtime
```

## Sem worker automático (ainda útil)
Rode `agent_loop.ps1` sem `-WorkerCmd`: ele cria lock + worktree + prompt; você cola o prompt no ChatGPT/Gemini/OpenCode manualmente. Zero custo extra.

## Regras anti-conflito
- 1 tarefa = 1 lock = 1 worktree = 1 agente.
- Só integra com pipeline verde.
- `docs/STATUS.md` / `TASK_BOARD.md` / `build_and_test.ps1` / `runtime/guest_rt.h`: serializar.
- Sem rebase/reset/clean/stash/rewrite history. Sem tocar `main`.

## Limites reais
- Local "sem cota", mas limitado por CPU/RAM/VRAM e qualidade do modelo.
- GitHub Actions free tem cota mensal; prefira validação local.
- ChatGPT/Gemini: convenientes, mas não ilimitados/grátis no modo automático.
