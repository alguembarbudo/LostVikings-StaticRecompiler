# LV1 Candidate A ? revis?o de xrefs + decode (2026-12-30)

Status: **read-only / est?tico / documental**. Sem implementa??o de decoder, IR, lifter ou codegen. Sem commit/push/PR/merge.

## 1) Identidade do bin?rio (antes/depois)
- Path: `C:\Games\Lost Vikings 1\VIKINGS.EXE`
- SHA-256 esperado: `7EB81EC3C39BD96145671EC8616D48FBBC27C779485B61936DB38F962F79B21B`
- SHA-256 antes: `7EB81EC3C39BD96145671EC8616D48FBBC27C779485B61936DB38F962F79B21B`
- SHA-256 depois: `7EB81EC3C39BD96145671EC8616D48FBBC27C779485B61936DB38F962F79B21B`
- Match esperado: **SIM**
- Arquivo inalterado (antes==depois): **SIM**
- Tamanho: 142224 bytes

## 2) Escopo e m?todo

### Fato (m?todo executado)
- Hash SHA-256 lido do arquivo original antes e depois da an?lise.
- Varredura de bytes brutos no load module (file offset >= 0x200) procurando opcodes `E8` (CALL rel16) e `E9` (JMP rel16) cujo destino calculado fosse `0x2352` (load).
- Para cada candidato: confer?ncia manual dos 3 bytes, c?lculo do displacement (`int16` little-endian) e do destino (`origin + 3 + disp`).
- Confirma??o de boundary de instru??o por desassemblagem local com `objdump -D -b binary -m i8086` ancorada em janelas de file offsets ao redor de cada origem (n?o linear a partir de 0 sem ?ncora).
- Confirma??o independente da Candidate A por compara??o byte-a-byte e decodifica??o manual dos 14 opcodes.
- Varredura de entradas para o miolo `0x2353..0x237E`: `E8/E9 rel16`, `Jcc short (70..7F)`, `Jcc near (0F 80..0F 8F)` com destino no miolo (excluindo origens dentro do pr?prio range).

### Limita??o metodol?gica (importante)
- Uma varredura por bytes `E8`/`E9` encontra **candidatos**; bytes id?nticos podem ocorrer dentro de operandos/dados/outros encodings. Por isso cada hit foi promovido/rebaixado apenas ap?s checagem de boundary.
- `objdump` em modo linear pode dessincronizar em dados. Aqui foi usado apenas como evid?ncia local ancorada (janelas espec?ficas) e cruzado com o tamanho/bytes das instru??es vizinhas.
- N?o foi constru?da prova de reachability completa por CFG global. "Boundary confirmado" abaixo significa: offset est? em posi??o de in?cio de instru??o dentro de sequ?ncia local coerente; n?o equivale a prova formal de execu??o em runtime.
- JMP/CALL indiretos, tabelas de salto, ou fluxos calculados n?o s?o detectados por varredura rel16/Jcc.

## 3) Candidate A ? confirma??o byte-a-byte (14 instru??es)

- Range load: `0x2352..0x237E` (inclusive)
- Range file: `0x02552..0x0257E` (inclusive)
- Tamanho: 45 bytes
- Bytes: `B8 00 00 F7 06 DA 86 FF FF 74 06 E8 98 0B A1 DC 86 0B 06 DE 86 A3 B6 03 A1 B6 03 33 06 BA 03 23 06 B6 03 A3 B8 03 A1 B6 03 A3 BA 03 C3`
- Match byte-a-byte com tabela: **SIM**

| # | load | file | bytes | len | decode | notas |
|---:|---:|---:|---|---:|---|---|
| 1 | 0x2352 | 0x02552 | `B8 00 00` | 3 | MOV AX,0x0000 |  |
| 2 | 0x2355 | 0x02555 | `F7 06 DA 86 FF FF` | 6 | TEST word ptr [0x86DA],0xFFFF |  |
| 3 | 0x235B | 0x0255B | `74 06` | 2 | JZ short +0x06 -> 0x2363 | destino 0x235B+2+0x06=0x2363 |
| 4 | 0x235D | 0x0255D | `E8 98 0B` | 3 | CALL rel16 disp=0x0B98 -> 0x2EF8 (file 0x030F8) | destino 0x235D+3+0x0B98=0x2EF8 (file 0x030F8); CALL near, mesmo segmento |
| 5 | 0x2360 | 0x02560 | `A1 DC 86` | 3 | MOV AX,[0x86DC] |  |
| 6 | 0x2363 | 0x02563 | `0B 06 DE 86` | 4 | OR AX,word ptr [0x86DE] |  |
| 7 | 0x2367 | 0x02567 | `A3 B6 03` | 3 | MOV word ptr [0x03B6],AX |  |
| 8 | 0x236A | 0x0256A | `A1 B6 03` | 3 | MOV AX,word ptr [0x03B6] |  |
| 9 | 0x236D | 0x0256D | `33 06 BA 03` | 4 | XOR AX,word ptr [0x03BA] |  |
| 10 | 0x2371 | 0x02571 | `23 06 B6 03` | 4 | AND AX,word ptr [0x03B6] |  |
| 11 | 0x2375 | 0x02575 | `A3 B8 03` | 3 | MOV word ptr [0x03B8],AX |  |
| 12 | 0x2378 | 0x02578 | `A1 B6 03` | 3 | MOV AX,word ptr [0x03B6] |  |
| 13 | 0x237B | 0x0257B | `A3 BA 03` | 3 | MOV word ptr [0x03BA],AX |  |
| 14 | 0x237E | 0x0257E | `C3` | 1 | RET near | RET near; limite f?sico do trecho |

### Confirma??es espec?ficas
- JZ em 0x235B: bytes `74 06`, disp8=+6, next IP=0x235D, destino=**0x2363**. OK.
- CALL em 0x235D: bytes `E8 98 0B`, disp16=0x0B98 (2968), next IP=0x2360, destino=**0x2EF8** (file 0x030F8). OK.
- RET em 0x237E: byte `C3`. OK.
- Byte anterior (0x2351): `C3` (RET do bloco anterior).
- Bytes seguintes (0x237F..): `B9 00 01 E2 FE ...` (padr?o distinto; n?o continua??o da mesma sequ?ncia).

## 4) Xrefs para 0x2352 ? resultado individual (7 candidatos por varredura)

| # | kind | load origem | file origem | bytes origem | len | disp16 | destino calc. | boundary instru??o? | promo??o |
|---:|---|---:|---:|---|---:|---:|---:|---|---|
| 1 | CALL rel16 | 0x001E | 0x0021E | `E8 31 23` | 3 | 0x2331 (+9009) | 0x2352 | Confirmed instruction boundary (linear entry sequence from file 0x200). objdump anchored at 0x200 shows: 0x200..0x21D decode as 6 CALLs + MOV imm16,[disp16] (7 bytes) ending at 0x21D; next is 0x21E. | XREF CONFIRMADO (origem ? instru??o) |
| 2 | CALL rel16 | 0x0169 | 0x00369 | `E8 E6 21` | 3 | 0x21E6 (+8678) | 0x2352 | Confirmed instruction boundary in local coherent sequence. Preceded by AND word ptr [0x0334],0xFFFB at 0x0164 (83 26 34 03 FB, 5 bytes) => 0x169; 0x0161 is JMP 0x1280 (E9 1C 0F) => 0x164. Also reached by JMP at 0x018F (EB D8 -> 0x0169) and conditional flow at 0x013E. | XREF CONFIRMADO (origem ? instru??o) |
| 3 | JMP rel16 | 0x0191 | 0x00391 | `E9 BE 21` | 3 | 0x21BE (+8638) | 0x2352 | Confirmed instruction boundary in local coherent sequence. Preceded by JMP short 0x0169 at 0x018F (EB D8, 2 bytes) => 0x0191. Also targeted by JNE at 0x0172 (75 1D -> 0x0191). | XREF CONFIRMADO (origem ? instru??o) |
| 4 | CALL rel16 | 0x04E3 | 0x006E3 | `E8 6C 1E` | 3 | 0x1E6C (+7788) | 0x2352 | Confirmed instruction boundary in local coherent sequence. Preceded by CALL 0x0330 at 0x04E0 (E8 4D FC, 3 bytes) => 0x04E3; 0x04E0 preceded by MOV $0x1,0xA39C at 0x04DA (C7 06 9C A3 01 00) => 0x04E0. Sequence continues coherently through 0x04F1/0x04F4. | XREF CONFIRMADO (origem ? instru??o) |
| 5 | CALL rel16 | 0x04F1 | 0x006F1 | `E8 5E 1E` | 3 | 0x1E5E (+7774) | 0x2352 | Confirmed instruction boundary in local coherent sequence. Preceded by PUSH AX at 0x04F0 (50, 1 byte) => 0x04F1; 0x04EE is JMP short 0x04C3 (EB D3) => 0x04F0; 0x04EC JB 0x04F0. Coherent. | XREF CONFIRMADO (origem ? instru??o) |
| 6 | CALL rel16 | 0x089D | 0x00A9D | `E8 B2 1A` | 3 | 0x1AB2 (+6834) | 0x2352 | Confirmed instruction boundary in local coherent sequence. Preceded by LCALL 0x0C83:0x1897 at 0x0A98 (9A 97 18 83 0C, 5 bytes) => 0x0A9D; 0x0A94 is CALL *0x2BA6(%SI) (FF 94 A6 2B, 4 bytes) => 0x0A98. | XREF CONFIRMADO (origem ? instru??o) |
| 7 | CALL rel16 | 0x1C1F | 0x01E1F | `E8 30 07` | 3 | 0x0730 (+1840) | 0x2352 | Confirmed instruction boundary in local coherent sequence. Preceded by CALL 0x2147 at 0x1C1C (E8 28 03, 3 bytes) => 0x1C1F; 0x1C19 is MOV [0x0441],AX (A3 41 04) => 0x1C1C. | XREF CONFIRMADO (origem ? instru??o) |

### Evid?ncia por xref (detalhe)
#### Xref 1 ? CALL rel16 @ load 0x001E / file 0x0021E
- Bytes: `E8 31 23` (opcode + disp16 LE)
- Displacement (int16): 9009 (0x2331)
- C?lculo: next_ip = 0x001E + 3 = 0x0021; target = 0x0021 + (+9009) = 0x2352. OK
- Boundary: Confirmed instruction boundary (linear entry sequence from file 0x200). objdump anchored at 0x200 shows: 0x200..0x21D decode as 6 CALLs + MOV imm16,[disp16] (7 bytes) ending at 0x21D; next is 0x21E.
- Evid?ncia local: 0x200 entry-sequence linear decode (objdump)
- Classifica??o: **confirmado**

#### Xref 2 ? CALL rel16 @ load 0x0169 / file 0x00369
- Bytes: `E8 E6 21` (opcode + disp16 LE)
- Displacement (int16): 8678 (0x21E6)
- C?lculo: next_ip = 0x0169 + 3 = 0x016C; target = 0x016C + (+8678) = 0x2352. OK
- Boundary: Confirmed instruction boundary in local coherent sequence. Preceded by AND word ptr [0x0334],0xFFFB at 0x0164 (83 26 34 03 FB, 5 bytes) => 0x169; 0x0161 is JMP 0x1280 (E9 1C 0F) => 0x164. Also reached by JMP at 0x018F (EB D8 -> 0x0169) and conditional flow at 0x013E.
- Evid?ncia local: objdump windows 0x330..0x370 and 0x388..0x398 (file offsets)
- Classifica??o: **confirmado**

#### Xref 3 ? JMP rel16 @ load 0x0191 / file 0x00391
- Bytes: `E9 BE 21` (opcode + disp16 LE)
- Displacement (int16): 8638 (0x21BE)
- C?lculo: next_ip = 0x0191 + 3 = 0x0194; target = 0x0194 + (+8638) = 0x2352. OK
- Boundary: Confirmed instruction boundary in local coherent sequence. Preceded by JMP short 0x0169 at 0x018F (EB D8, 2 bytes) => 0x0191. Also targeted by JNE at 0x0172 (75 1D -> 0x0191).
- Evid?ncia local: objdump windows 0x360..0x398 (file offsets)
- Classifica??o: **confirmado**

#### Xref 4 ? CALL rel16 @ load 0x04E3 / file 0x006E3
- Bytes: `E8 6C 1E` (opcode + disp16 LE)
- Displacement (int16): 7788 (0x1E6C)
- C?lculo: next_ip = 0x04E3 + 3 = 0x04E6; target = 0x04E6 + (+7788) = 0x2352. OK
- Boundary: Confirmed instruction boundary in local coherent sequence. Preceded by CALL 0x0330 at 0x04E0 (E8 4D FC, 3 bytes) => 0x04E3; 0x04E0 preceded by MOV $0x1,0xA39C at 0x04DA (C7 06 9C A3 01 00) => 0x04E0. Sequence continues coherently through 0x04F1/0x04F4.
- Evid?ncia local: objdump window 0x6C0..0x700 (file offsets)
- Classifica??o: **confirmado**

#### Xref 5 ? CALL rel16 @ load 0x04F1 / file 0x006F1
- Bytes: `E8 5E 1E` (opcode + disp16 LE)
- Displacement (int16): 7774 (0x1E5E)
- C?lculo: next_ip = 0x04F1 + 3 = 0x04F4; target = 0x04F4 + (+7774) = 0x2352. OK
- Boundary: Confirmed instruction boundary in local coherent sequence. Preceded by PUSH AX at 0x04F0 (50, 1 byte) => 0x04F1; 0x04EE is JMP short 0x04C3 (EB D3) => 0x04F0; 0x04EC JB 0x04F0. Coherent.
- Evid?ncia local: objdump window 0x6C0..0x700 (file offsets)
- Classifica??o: **confirmado**

#### Xref 6 ? CALL rel16 @ load 0x089D / file 0x00A9D
- Bytes: `E8 B2 1A` (opcode + disp16 LE)
- Displacement (int16): 6834 (0x1AB2)
- C?lculo: next_ip = 0x089D + 3 = 0x08A0; target = 0x08A0 + (+6834) = 0x2352. OK
- Boundary: Confirmed instruction boundary in local coherent sequence. Preceded by LCALL 0x0C83:0x1897 at 0x0A98 (9A 97 18 83 0C, 5 bytes) => 0x0A9D; 0x0A94 is CALL *0x2BA6(%SI) (FF 94 A6 2B, 4 bytes) => 0x0A98.
- Evid?ncia local: objdump window 0xA60..0xAA8 (file offsets)
- Classifica??o: **confirmado**

#### Xref 7 ? CALL rel16 @ load 0x1C1F / file 0x01E1F
- Bytes: `E8 30 07` (opcode + disp16 LE)
- Displacement (int16): 1840 (0x0730)
- C?lculo: next_ip = 0x1C1F + 3 = 0x1C22; target = 0x1C22 + (+1840) = 0x2352. OK
- Boundary: Confirmed instruction boundary in local coherent sequence. Preceded by CALL 0x2147 at 0x1C1C (E8 28 03, 3 bytes) => 0x1C1F; 0x1C19 is MOV [0x0441],AX (A3 41 04) => 0x1C1C.
- Evid?ncia local: objdump window 0x1E00..0x1E30 (file offsets)
- Classifica??o: **confirmado**

## 5) Verifica??o de entradas externas no miolo 0x2353..0x237E

- Varredura bruta (rel16 CALL/JMP + Jcc8 + Jcc16) por destino dentro de 0x2353..0x237E, excluindo origens dentro de 0x2352..0x237E: **0 hit(s)**.
- Nenhum hit encontrado por esse m?todo.

### Interpreta??o (limitada)
- Fato: n?o h? CALL/JMP rel16/Jcc direto com destino no miolo segundo varredura por opcode.
- N?o provado: aus?ncia de entrada por JMP/CALL indireto (reg/mem), por tabela, por RET para endere?o empilhado, por overlap de instru??o, ou por fluxo auto-modificado (improv?vel, mas n?o demonstrado).
- Portanto: "sem xref externo direto observado" ? fato; "sem qualquer entrada externa" permanece hip?tese forte por?m n?o formalmente provada.

## 6) Callee 0x2EF8 (observa??o m?nima, n?o auditado)
- Bytes iniciais (load 0x2EF8): `C7 06 DC 86 00 00 F7 06 DA 86 FF FF 74 64 ...`
- Decodifica??o local (objdump ancorado em 0x30F0 file): `MOV word ptr [0x86DC],0x0000`; `TEST word ptr [0x86DA],0xFFFF`; `JZ +0x64 -> 0x2F62` ...
- Sequ?ncia tamb?m mostra padr?o de acesso a porta (`BA 01 02` / `EC` / `IN AL,DX` aparece adiante no bloco, observado em auditoria anterior) ? **sem auditoria completa de sem?ntica/efeitos colaterais**.
- Consequ?ncia: caminho ZF==1 evita CALL 0x2EF8, mas n?o elimina necessidade de contrato de estado inicial (mem?ria/DS/flags/stack).

## 7) Limita??es e blockers restantes
- DS/segmenta??o/runtime MZ n?o comprovados (endere?os absolutos s?o DS:disp16 no encoding, mas valor/base de DS desconhecido).
- Contrato de stack/calling convention n?o demonstrado (RET near pressup?e palavra de retorno no topo da pilha; callers m?ltiplos sugerem conven??o est?vel, mas n?o provada).
- Flags AF p?s-ALU s?o indefinidas em x86; oracle n?o deve comparar AF sem regra expl?cita.
- Sem prova de reachability global/CFG; sem prova contra entradas indiretas no miolo.
- Callee 0x2EF8 n?o auditado; caminho ZF==0 permanece bloqueado para PoC segura.
- Nenhum teste diferencial executado (e n?o deve ser executado no bin?rio original aqui).

## 8) Status final
- **Aprovado para pr?xima valida??o documental (gate t?cnico-documental): SIM, com ressalvas.**
- **Aprovado para implementa??o de lifter/IR/codegen: N?O.** (gate permanece bloqueado at? oracle/estado inicial/DS/stack/flag-observability definidos e caminho de teste escolhido formalmente.)
- Recomenda??o: pr?xima etapa documental = congelar contrato de oracle para caminho ZF==1 (estado m?nimo, mem?ria observ?vel, flags compar?veis, stack/retorno), mantendo callee 0x2EF8 fora do escopo.

## 9) Comandos/metodologia (resumo reprodut?vel)
- Hash: Python `hashlib.sha256` sobre `C:\Games\Lost Vikings 1\VIKINGS.EXE` (antes/depois).
- Scan xrefs/miolo: Python script lendo bytes, calculando rel16/Jcc8/Jcc16.
- Boundary/disassembly: `objdump -D -b binary -m i8086 --start-address=<file> --stop-address=<file> "C:\Games\Lost Vikings 1\VIKINGS.EXE"` (endere?os como file offsets; sem `--adjust-vma` nesta m?quina gerou VMA=file offset, o que exigiu cuidado para n?o confundir com load offset).
- Nenhum comando escreveu no execut?vel; nenhum arquivo foi copiado para o repo; nenhum commit/push/PR/merge executado.
