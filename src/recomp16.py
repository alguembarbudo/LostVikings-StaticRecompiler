"""Tiny fail-fast x86-16 decode + AOT C emitter foundation.

This is a compiler frontend/backend prototype, not a game runtime or a claim
that Candidate A's complete function ABI/segment model is solved.
"""
from dataclasses import dataclass
from pathlib import Path
import argparse

@dataclass(frozen=True)
class Insn:
    op: str
    args: tuple
    offset: int
    size: int

# Deliberately narrow decoder: only encodings covered by explicit tests.
# 16-bit addressing uses mod/rm forms; unsupported forms fail closed.
def decode_one(code: bytes, ip: int = 0) -> Insn:
    if not code:
        raise ValueError("truncated instruction")
    b = code[0]
    if b == 0xB8 and len(code) >= 3:  # MOV AX, imm16
        return Insn("mov_ax_imm", (int.from_bytes(code[1:3], "little"),), ip, 3)
    if b == 0xC3:
        return Insn("ret", (), ip, 1)
    if b == 0x74 and len(code) >= 2:  # JZ rel8
        rel = int.from_bytes(code[1:2], "little", signed=True)
        return Insn("jz_rel8", (ip + 2 + rel,), ip, 2)
    if b == 0xEB and len(code) >= 2:  # JMP rel8
        rel = int.from_bytes(code[1:2], "little", signed=True)
        return Insn("jmp_rel8", (ip + 2 + rel,), ip, 2)
    raise ValueError(f"unsupported/truncated opcode 0x{b:02X} at offset 0x{ip:X}")

def decode_block(code: bytes, start_ip: int = 0):
    out, pos = [], 0
    while pos < len(code):
        ins = decode_one(code[pos:], start_ip + pos)
        out.append(ins)
        pos += ins.size
    return out

def emit_c(insns, symbol="translated_block"):
    """Emit a native C function from the supported straight-line subset.

    Branches/segment addressing and external calls are rejected until their
    guest contract is represented explicitly in the runtime ABI.
    """
    lines = ["#include <stdint.h>", "#include <stdlib.h>",
             "typedef struct { uint16_t ax; uint16_t ip; uint16_t sp; uint8_t zf; } Guest16;",
             f"void {symbol}(Guest16 *s) {{", "  if (!s) abort();"]
    for i in insns:
        if i.op == "mov_ax_imm":
            lines.append(f"  s->ax = 0x{i.args[0]:04X};")
        elif i.op == "ret":
            lines.append("  s->ip = *(uint16_t *)(uintptr_t)s->sp; s->sp = (uint16_t)(s->sp + 2); return;")
        else:
            raise ValueError(f"not yet codegen-supported: {i.op} @0x{i.offset:X}")
    lines += ["}", ""]
    return "\n".join(lines)

def main():
    p = argparse.ArgumentParser(description="Fail-fast x86-16 AOT C emitter prototype")
    p.add_argument("input", type=Path)
    p.add_argument("-o", "--output", type=Path, required=True)
    args = p.parse_args()
    code = args.input.read_bytes()
    insns = decode_block(code)
    args.output.write_text(emit_c(insns), encoding="utf-8")
    print(f"decoded {len(insns)} instruction(s); emitted {args.output}")

if __name__ == "__main__":
    main()
