# Handoff — agente ChatGPT (OpenAI) — Task 2 (CALL 0x2EF8 / porta 0x201)

## Status

- **Concluído no escopo de evidência/contrato/verificação** (Task 2 do `docs/TASK_BOARD.md`).
- A implementação do device model **não** foi feita: por design, `CALL rel16 0x235D -> 0x2EF8` permanece **fail-fast** no codegen. Nenhuma semântica do callee foi simulada.
- Branch: `agent/chatgpt-call-contract` (worktree `...\LostVikings-StaticRecompiler-agents\chatgpt`), base `2e38a7e`.
- Commits na branch:
  - `5f0f929` — entrega inicial (golden/verificador/contrato/handoff).
  - `3563670` — **commit substantivo desta sessão**: golden estendido, verificador com selftest, documento de contrato expandido, correção de evidência e hook no pipeline.
  - O commit de atualização deste handoff é o commit de docs no HEAD da branch (posterior a `3563670`).

## Arquivos alterados (em `3563670`)

- `tests/golden/lv1_call_2ef8_port201.json` — golden expandido (357 linhas, JSON canônico):
  - instruções/bytes/limites das duas rotinas (38/38 instruções; 138 e 73 bytes);
  - `boundaries`, `control_flow` (RETs/CALLs/Jcc/loops), `stack`, `xref_scan`;
  - `caller_context` (janela Candidate A), `init_context` (`0x2A55..0x2A83`);
  - `global_family` com as 10 palavras exigidas e **43 sites** byte-pinned;
  - `related_context`: calibração `0x79A8`, ilha `0x7A44` e ISR de teclado `0x6440`.
- `scripts/verify_lv1_call_2ef8_port201.py` — verificador independente (sem decoder Rust): compara bytes crus, decodifica alvos rel16/rel8, endereços LE e relocações MZ, cruza com `objdump -m i8086`, e tem modo `--selftest` (mutações em memória).
- `docs/CALL_CONTRACT_PORT_0x201.md` — reescrito/expandido: evidência indexada, semântica das rotinas, tabela da família global, modelo mínimo de device/IF/timing, ordem futura de implementação e não-objetivos.
- `docs/CALLEE_CONTRACT_LV1_0x2EF8.md` — adendo apontando para o novo artefato e corrigindo a classificação de `0x7A44`.
- `scripts/build_and_test.ps1` — passo de `--selftest` do verificador dentro do gate `LV1_EXE`.
- `docs/handoffs/chatgpt.md` — este arquivo.

## Comandos/testes executados (todos verdes)

Executável lido somente de `C:\Games\Lost Vikings 1\VIKINGS.EXE`; SHA-256 confere `7EB81EC3...79B21B`. Nenhuma cópia do exe foi criada no repositório (o selftest muta bytes apenas em memória; artefatos temporários ficam em `out/` e no temp do sistema, ambos fora do Git).

- `python scripts/verify_lv1_call_2ef8_port201.py "C:\Games\Lost Vikings 1\VIKINGS.EXE"`
  → `PORT201_CONTRACT_PASS` (exit 0), com tokens:
  `SHA256_OK`, `CALLSITE_OK 0x235D -> 0x2EF8 ret=0x2360`,
  `BYTES_OK` (138/73), `INSN_BYTES_OK count=38` ×2, `OBJDUMP_OK` ×2,
  `BOUNDARIES_OK`, `PORT201_OK in=4 out=1 dx_imm_201=2`,
  `IF_OK cli=1 sti=4 stc=1 all_79fb_rets_preceded_by_sti=True`,
  `NESTED_CALL_OK 0x2F37 -> 0x79FB`, `GLOBALS_OK` ×2,
  `CONTROL_FLOW_OK`, `XREF_SCAN_OK targets=3 dx201_module_sites=3`,
  `CALLER_CONTEXT_OK sites=4`, `INIT_CONTEXT_OK sites=14`,
  `GLOBAL_FAMILY_OK addresses=10 sites=43`, `RELATED_CONTEXT_OK blocks=3 reloc_sites=93`.
- `python scripts/verify_lv1_call_2ef8_port201.py --selftest "<exe>"`
  → `SELFTEST_OK 4/4 mutations detected` (IN `0x2F09`, disp `0x86DE` em `0x2365`, RET `0x2F81`, rel16 do CALL `0x2F38`); `PORT201_CONTRACT_PASS`, exit 0.
- Imagem sintética do mesmo tamanho com bytes zerados (não-cópia do exe) → script exit **1** com `FAIL:`.
- `cargo test` → **14 passed; 0 failed** (suíte `tests/candidate_a.rs`), exit 0.
- `$env:LV1_EXE="C:\Games\Lost Vikings 1\VIKINGS.EXE"; powershell -NoProfile -ExecutionPolicy Bypass -File scripts/build_and_test.ps1`
  → `ALL TESTS PASS`, `GUEST_RUNTIME_TESTS_PASS`, `AARCH64_OBJECTS_OK`,
  `GOLDEN_DECODE_PASS` (14/14), `MZ_MAP_PASS` (93 relocs; DGROUP `0x184E`; DS:0x86DE→0x20BBE),
  `PORT201_CONTRACT_PASS`, `SELFTEST_OK 4/4`, `PIPELINE_EXIT=0`.
- `python -m py_compile` do verificador e `git diff --check` sem problemas.

## Achados principais (evidência estática)

- **Limites**: `0x2EF8..0x2F81` = 138 bytes/38 insns (RET em `0x2F72` e `0x2F81`; byte anterior `0x2EF7=C3`; próximo `0x2F82=3D FF FF`). `0x79FB..0x7A43` = 73 bytes/38 insns (4 RETs `0x7A31/38/40/43`; `0x79FA=C3`; próximo `0x7A44=BA 03 00`).
- **Porta 0x201**: `MOV DX,0x0201` em `0x2F06` e `0x79FF`; `IN AL,DX` em `0x2F09,0x7A04,0x7A05,0x7A19`; `OUT DX,AL` em `0x7A03`. No módulo há uma 3ª carga de DX=0x201 em `0x79AE` (rotina de calibração `0x79A8`).
- **IF**: `CLI` apenas em `0x7A02`; `STI` em `0x7A30/37/3F/42`; `STC` em `0x7A41`; `CLC` em `0x7A20`. Todos os 4 RETs de `0x79FB` são precedidos por `STI`; timeout é `STC;STI;RET` (`CF=1`).
- **Loops de timing**: `LOOPE 0x7A0A -> 0x7A05` e `0x7A1E -> 0x7A19`; `JCXZ 0x7A0C -> 0x7A41`. Alvos conferidos por rel8 e caem em fronteiras de instrução.
- **Stack/registradores**: nenhum PUSH/POP ou operando BP nas duas rotinas; 1 CALL interno em `0x2EF8` (`0x2F37`); efeito de stack líquido 0; clobbera AX/BX/CX/DX e flags; preserva SI/DI/BP e segmentos.
- **Xrefs E8 rel16 (varredura ingênua de módulo, pinada)**: `0x2EF8` tem 1 caller (`0x235D`); `0x79FB` tem 2 (`0x2F37`, `0x2A5E`); `0x79A8` tem 1 (`0x2A55`).
- **Família global**:
  - `0x86D2/D4/D6/D8` = limiares dos eixos (init `0x2A66/6C/72/79` a partir de AX/BX ±0x19/+0x32); `0x86DA` = flag de joystick presente/calibrado (`0` em `0x2A58`, `1` em `0x2A7D`); `0x86DC` = palavra de status do joystick produzida por `0x2EF8`; `0x86DE` = **máscara de teclado/entrada** (não é joystick) ORada em `0x2363`.
  - `0x03CC` = palavra de modo (valores observados 0/1/0x8000/0x8002); `0x2EF8` força `[0x86DC]=FFFF` quando `[0x03CC]==0x8000` e `[0x86DC]!=0`.
  - `0xA39E` = budget/fator de calibração dos loops; `0xA3A2` = snapshot do CX restante da sonda.
- **Ciclo de vida**: a calibração `0x79A8..0x79FA` (83 bytes) usa PIT canal 0 (`0x40/0x43`), portas de gameport e mede ticks (`0x1BF8`) para ajustar `0xA39E += 0x10`. O init `0x2A55..0x2A83` calibra, sonda e só então publica limiares e `0x86DA=1`.
- **`0x86DE`**: produzida pelo ISR de teclado em `0x6440` (OR no make `0x647B`, AND no break `0x648E`, FFFF em modo especial `0x651F`; EOI PIC `0x20` e IRET). O ISR faz `MOV BP,0x184E` em `0x644A`, cujo imediato é **relocação MZ em `0x644B`** (confirmado nas 93 relocações), e `MOV DS,BP` em `0x644D` → `DS = load_seg + 0x184E`, restaurado por `POP DS` em `0x64B4`. Evidência útil para a Task 3 (preservação de DS).
- **Correção importante**: `0x7A44..0x7A5B` **não é** uma rotina de delay comprovada. É uma ilha de bytes não referenciada (sem xref externo; único branch é o LOOP interno `0x7A59->0x7A4F`), com prólogo `F7 F2 = DIV DX` que usa DX como parte alta do dividendo e divisor (sempre overflow `#DE` em 16 bits), seguida de tabela de words ascendente em `0x7A5C`. O encoding `F7 26 9E A3` em `0x7A49` não é acesso executado a `0xA39E`; essa afirmação falsa foi removida do golden.
- `0x2EF8` **não** testa o carry de timeout retornado por `0x79FB`; apenas o caller de init `0x2A5E` usa `JB`.

## Pendências (fora do escopo desta task)

1. Implementar `IF` no estado do guest e hooks `guest_io_in8/out8` (hoje `GuestState` em `runtime/guest_rt.h` só tem registradores, flags aritméticas e memória; não há IF/I/O/device).
2. Estender decoder/IR/codegen para `IN/OUT` (DX e imm8), `CLI/STI/STC/CLC`, `LOOPE`, `JCXZ`; manter opcodes desconhecidos rejeitados.
3. Modelo determinístico da porta `0x201` (botões ativos-baixo bits 4..7; timers RC dos eixos bits 0..3) com **script de amostras/ticks**; sem isso `AX/BX/CX/[0xA3A2]/[0x86DC]` são não-determinísticos.
4. Se `0x79A8` for elevada, modelar também o PIT (`0x40/0x43`) ou fonte de ticks equivalente.
5. Elevar `0x79FB` e `0x2EF8` **juntas**, com testes diferenciais usando scripts de porta fixos e a família global pinada; só então reconsiderar liberar o caminho ZF==0 do Candidate A.
6. Task 3 (Claude) pode aproveitar a evidência de DS do ISR (`0x644A..0x644D`, reloc `0x644B`, `POP DS 0x64B4`) e a confirmação do MZ map (`DGROUP=load_seg+0x184E`).

## Restrições respeitadas

- Sem alteração de codegen/runtime/decoder Rust para simular o callee; `CALL rel16` continua bloqueado por padrão.
- Não toquei em `main`; sem merge/rebase/reset/clean/stash; sem push, PR ou merge; commits apenas na branch `agent/chatgpt-call-contract`.
- Executável original apenas lido; nenhum exe/DAT/binário versionado; artefatos locais em `out/` (ignorado) e no temp do sistema.
- Não editei `docs/TASK_BOARD.md`.
