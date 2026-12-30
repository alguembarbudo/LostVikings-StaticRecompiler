# Status (execução)

## Atual (branch feat/candidate-a-zf1-exec)
- Primeiro caminho AOT executável implementado para Candidate A (LV1/VIKINGS.EXE, range load 0x2352..0x237E).
- Decoder x86-16 + IR + codegen AOT para C e AArch64 (sem interpretador x86 em runtime).
- `CALL rel16` não resolvido (0x2EF8) permanece **bloqueado**: codegen falha por padrão; modo stub explícito gera fail-fast em runtime (`error_code=1`).
- Testes Rust: `cargo test -q` (10 passed) cobrindo decode/IR/codegen/fail-fast e vetores ZF=1 (casos 1-3) + caso 4 bloqueado.
- Diferencial C compilado (host MinGW GCC) vs referência independente: PASS (casos 1-3; caso 4 bloqueado).
- Compilação ARM64 (devkitA64 `aarch64-none-elf-gcc`) dos objetos gerados: OK.

## Comandos
```powershell
cargo test -q
powershell -ExecutionPolicy Bypass -File scripts/build_and_test.ps1
```

## Limitações
- Sem DS/SS/CS real (memória flat 64KB); sem ABI DOS completa; sem callee 0x2EF8.
- Sem empacotamento NRO/Switch ainda; próximo passo: runtime guest completo + harness de link + ampliar subset/fluxos validados.
- Nenhum binário/ROM/DAT original no repo.
