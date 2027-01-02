# Status (execução)

## Atualização: guest runtime segmentado
- Adicionado contrato `GuestState` expandido com registradores gerais x86-16 (AX/BX/CX/DX/SI/DI/BP/SP/IP), segmentos CS/DS/ES/SS, flags e estado de término.
- Adicionados helpers explícitos de endereço físico real-mode (20-bit wrap), leituras/escritas little-endian, wrap de offset de 16 bits e PUSH/POP/RET near via SS:SP.
- Adicionado teste C independente para bases de segmento, wrap de offset, wrap de 1 MiB, stack e falha por memória insuficiente.
- Script PowerShell estendido para executar os testes host e compilar objetos auxiliares para AArch64.

## Limites importantes
- O gerador Candidate A ainda emite o ABI flat de 64 KiB legado; o novo runtime segmentado é uma camada isolada e ainda não está conectado ao codegen.
- Política A20 está fixada em wrap de 20 bits; não representa máquinas com A20 habilitado.
- CALL rel16 para 0x2EF8 permanece sem contrato e bloqueado.
- Compilação de objetos não equivale a link de runtime/NRO ou validação em Switch.
- Nenhum executável original, ROM, DAT ou binário gerado é versionado.

## Validação
- Não executada neste ambiente remoto. Rodar `cargo test -q` e `powershell -ExecutionPolicy Bypass -File scripts/build_and_test.ps1` no Windows com MinGW/devkitA64.
