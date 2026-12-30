"""Fail-fast x86-16 subset decoder and AOT C emitter prototype."""
from dataclasses import dataclass
from pathlib import Path
import argparse

@dataclass(frozen=True)
class Insn:
    op: str
    args: tuple
    offset: int
    size: int

def w(code, p):
    if p+2>len(code): raise ValueError("truncated word operand")
    return int.from_bytes(code[p:p+2],"little")

def decode_one(code: bytes, ip: int=0) -> Insn:
    if not code: raise ValueError("truncated instruction")
    b=code[0]
    if b==0xB8 and len(code)>=3: return Insn("mov_ax_imm",(w(code,1),),ip,3)
    if b==0xC3: return Insn("ret",(),ip,1)
    if b in (0x74,0xEB) and len(code)>=2:
        d=int.from_bytes(code[1:2],"little",signed=True)
        return Insn("jz" if b==0x74 else "jmp",(ip+2+d,),ip,2)
    if b in (0xA1,0xA3) and len(code)>=3:
        return Insn("load_ax" if b==0xA1 else "store_ax",(w(code,1),),ip,3)
    if b in (0xA9,0x0D,0x35,0x25) and len(code)>=3:
        name={0xA9:"test_imm",0x0D:"or_imm",0x35:"xor_imm",0x25:"and_imm"}[b]
        return Insn(name,(w(code,1),),ip,3)
    raise ValueError(f"unsupported/truncated opcode {b:02X} at {ip:X}")

def decode_block(code: bytes,start_ip:int=0):
    out=[]; p=0
    while p<len(code):
        x=decode_one(code[p:],start_ip+p); out.append(x); p+=x.size
    return out

def emit_c(insns,symbol="translated_block"):
    L=["#include <stdint.h>","#include <stdlib.h>",
       "typedef struct { uint16_t ax,ip,sp; uint8_t zf; uint8_t ds[65536]; } Guest16;",
       "static uint16_t rd(Guest16*s,uint16_t a){return (uint16_t)(s->ds[a]|((uint16_t)s->ds[(uint16_t)(a+1)]<<8));}",
       "static void wr(Guest16*s,uint16_t a,uint16_t v){s->ds[a]=(uint8_t)v;s->ds[(uint16_t)(a+1)]=(uint8_t)(v>>8);}",
       f"void {symbol}(Guest16*s){{","if(!s)abort();"]
    for x in insns:
        if x.op=="mov_ax_imm": L.append(f"s->ax=0x{x.args[0]:04X};")
        elif x.op=="load_ax": L.append(f"s->ax=rd(s,0x{x.args[0]:04X});")
        elif x.op=="store_ax": L.append(f"wr(s,0x{x.args[0]:04X},s->ax);")
        elif x.op=="or_imm": L.append(f"s->ax|=0x{x.args[0]:04X};s->zf=(s->ax==0);")
        elif x.op=="xor_imm": L.append(f"s->ax^=0x{x.args[0]:04X};s->zf=(s->ax==0);")
        elif x.op=="and_imm": L.append(f"s->ax&=0x{x.args[0]:04X};s->zf=(s->ax==0);")
        elif x.op=="test_imm": L.append(f"s->zf=((s->ax&0x{x.args[0]:04X})==0);")
        elif x.op=="ret": L.append("s->ip=rd(s,s->sp);s->sp=(uint16_t)(s->sp+2);return;")
        else: raise ValueError(f"codegen unsupported {x.op} at {x.offset:X}")
    return "\n".join(L+["}",""])

def main():
    p=argparse.ArgumentParser();p.add_argument("input",type=Path);p.add_argument("-o","--output",type=Path,required=True)
    a=p.parse_args(); ins=decode_block(a.input.read_bytes());a.output.write_text(emit_c(ins),encoding="utf-8")
    print(f"{len(ins)} instructions decoded; C emitted to {a.output}")
if __name__=="__main__":main()
