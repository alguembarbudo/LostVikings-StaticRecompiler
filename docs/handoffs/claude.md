# Handoff — agente Claude (DS init audit)

## Task 3 — Auditoria de preservação de `DS` na cadeia de init até `CALL 0x2352`
- Branch: `agent/claude-ds-audit` (worktree local `.../LostVikings-StaticRecompiler-agents/claude`)
- Status: concluído (evidência estática verificável; conclusão parcial/forte).

## Conclusão
**Parcial (forte evidência estática, não prova total de programa inteiro).**
- Provado por bytes: `0x2948` estabelece `DS = load_seg + 0x184E` (DGROUP) via `MOV AX,0x184E` relocado + `MOV DS,AX`, preserva/restaura DS ao redor da instalação do INT 24h e retorna com DS=DGROUP.
- Provado por scan/bytes: a sequência de entry `0x0000..0x001E` não altera DS; os corpos escaneados das rotinas `0x2948,0x2989,0x2AB8,0x7561,0x67FF(entry),0x2CA3,0x08B8,0x1080(primeiro ret)` não contêm mutação de DS além do setup controlado de `0x2948`.
- Suportado por evidência de callee: `0x6528` preserva DS (push/pop ds); `0x28A9` preserva DS; `0x79A8/0x79FB` não escrevem DS; `0x0D9F` preserva DS no caminho normal (`0x0DBA` é handler de erro/noreturn que força DS=0x184E).
- Não totalmente provado: grafo completo de callees (especialmente far calls de `0x7561` para `0x0BAD:*` e callback `0x76BC`), escritas indiretas, e efeitos de IRQ/INT além do scan estático.

## Arquivos
- `docs/DS_INIT_AUDIT_LV1.md`
- `scripts/verify_lv1_ds_init_audit.py`
- `tests/golden/lv1_ds_init_audit.json`
- `docs/handoffs/claude.md`
- `scripts/build_and_test.ps1` (hook opcional `== DS init audit verify ==` sob `LV1_EXE`)

## Comandos/testes executados
- `python scripts/verify_lv1_ds_init_audit.py "C:\Games\Lost Vikings 1\VIKINGS.EXE"` -> `DS_INIT_AUDIT_PASS`
- `cargo test` -> 14/14 passed (`candidate_a`), demais 0.
- `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/build_and_test.ps1` com `LV1_EXE` -> `ALL TESTS PASS`, `GUEST_RUNTIME_TESTS_PASS`, `AARCH64_OBJECTS_OK`, `GOLDEN_DECODE_PASS`, `MZ_MAP_PASS`, `DS_INIT_AUDIT_PASS` (EXIT=0)

## Achados
- Entry chain confirmada: `2948,2989,2AB8,7561,67FF,2CA3,08B8,1080`, `MOV [A39C],1`, `CALL 2352`.
- DGROUP estabelecido por `0x2948` (`MOV AX,0x184E` relocado; `MOV DS,AX`; push/pop DS ao redor de INT 24h; retorno em `0x2988`).
- Só 4 refs diretas a `0x86DA` no load image inteiro: `0x2355` TEST (Candidate A), `0x2A58` MOV 0, `0x2A7D` MOV 1, `0x2EFE` TEST (callee 0x2EF8). Nenhuma ref direta a `0x86DB`.
- Escritas de `0x86DA` ocorrem apenas no detector de joystick dentro de `0x2989` (falha -> 0, sucesso -> 1); isso reforça que o caminho ZF==0 do Candidate A é dependente de joystick.

## Pendências
- Auditar completamente callees far/rotinas em `0x0BAD:*` alcançadas por `0x7561` e callbacks (prova total de DS).
- Confirmar comportamento sob interrupções/IRQ reais (fora do escopo estático).
- Não houve alteração de codegen/runtime; `CALL 0x2EF8` segue fail-fast.
