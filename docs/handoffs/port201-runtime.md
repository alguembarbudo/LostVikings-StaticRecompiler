# Handoff — protótipo de runtime scripted para porta 0x201

- Branch: `feat/port201-device-runtime`
- Base: `feat/guest-state-segmented-runtime` (PR #3); branch separada, ainda não integrada.
- Status: **fase 1 implementada; integração com IR/codegen e execução do callee não implementadas**.

## Arquivos
- `runtime/guest_io.h`: trace scripted, verificação opcional de eventos ordenados `IN/OUT`, log opcional e erros sticky fail-closed.
- `runtime/guest_irq.h`: helpers `CLI/STI`, shadow por aposentadoria de instruções e consulta de elegibilidade de IRQ mascarável.
- `runtime/guest_rt.h`: `iflag` e `irq_shadow` anexados após `error_code`.
- `tests/runtime/test_guest_io.c`: testes de trace, mismatch, exaustão, porta não suportada, log cheio, script incompleto e STI shadow.
- `tests/runtime/test_guest_rt.c`: asserts para offsets preservados e novos offsets.
- `scripts/build_and_test.ps1`: executa o teste host e compila o teste como objeto AArch64.
- `docs/PORT201_DEVICE_MODEL_PLAN.md`, `docs/CALL_CONTRACT_PORT_0x201.md`, `docs/STATUS.md`: limites e critérios atualizados.

## Testes executados nesta sessão
- `gcc -O2 -Wall -Wextra -Werror -pedantic -std=c11 ... test_guest_io.c` -> `GUEST_IO_TESTS_PASS`.
- GCC com `-fsanitize=address,undefined` -> `GUEST_IO_TESTS_PASS`.
- Clang com `-Wall -Wextra -Werror -pedantic -std=c11` -> `GUEST_IO_TESTS_PASS`.
- Teste C isolado de `offsetof(GuestState,...)` confirmou os offsets antigos (`error_code=34`) e os novos (`iflag=36`, `irq_shadow=37`).

## Não executado / pendente
- `cargo test`: não executado (mudança apenas em runtime C; ainda deve rodar no checkout Windows antes da integração).
- `scripts/build_and_test.ps1`: não executado nesta sessão.
- Compilação devkitA64: não executada nesta sessão.
- Verificadores contra `VIKINGS.EXE`: não executados nesta sessão (o arquivo original não está disponível aqui).
- Sem integração com IR/codegen; sem modelo RC/ticks/ciclos, sem PIC/pending IRQ/delivery, sem golden diferencial das rotinas completas.
- `CALL 0x2EF8` permanece fail-fast; nenhum caminho foi desbloqueado.

## Semântica e cautelas
- A sequência scripted é apenas uma fonte explícita de bytes/eventos; não representa uma joystick real nem inferência de duração RC.
- O hook `guest_irq_instruction_retired` deve ser chamado exatamente uma vez por instrução x86 aposentada, inclusive STI. O contador sai de 2 para 1 no fim de STI e para 0 no fim da instrução seguinte (RET).
- `guest_irq_maskable_allowed` só informa elegibilidade; não entrega IRQ nem modela PIC. NMI/fault não são mascarados por esse helper.
- Nenhuma alteração em codegen, decoder, IR, `CALL rel16` fail-fast ou `main`.
