"""Fail-fast x86-16 decoder and small AOT C emitter."""
from dataclasses import dataclass
from pathlib import Path
import argparse

@dataclass(frozen=True)
class Insn:
    op: str
    args: tuple
    offset: int
    size: int

def word(code,p):
    if p+2>len(code): raise ValueError("truncated word")
    return int.from_bytes(code[p:p+2],"little")

def decode_one(code:bytes,ip:int=0)->Insn:
    if not code: raise ValueError("truncated instruction")
    b=code[0]
    if b==0xB8 and len(code)>=3:return Insn("mov_ax_imm",(word(code,1),),ip,3)
    if b==0xC3:return Insn("ret",(),ip,1)
    if b==0xE8 and len(code)>=3:
        d=int.from_bytes(code[1:3],"little",signed=True)
        return Insn("call_rel16",(ip+3+d,),ip,3)
    if b in (0x74,0xEB) and len(code)>=2:
        d=int.from_bytes(code[1:2],"little",signed=True)
        return Insn("jz" if b==0x74 else "jmp",(ip+2+d,),ip,2)
    if b in (0xA1,0xA3) and len(code)>=3:return Insn("load_ax" if b==0xA1 else "store_ax",(word(code,1),),ip,3)
    if b in (0xA9,0x0D,0x35,0x25) and len(code)>=3:
        return Insn({0xA9:"test_imm",0x0D:"or_imm",0x35:"xor_imm",0x25:"and_imm"}[b],(word(code,1),),ip,3)
    # ModRM direct [disp16], register AX (mod=00, r/m=110, reg=000).
    if b in (0xF7,0x0B,0x33,0x23) and len(code)>=4 and code[1]==0x06:
        disp=word(code,2)
        if b==0xF7:
            if len(code)<6:raise ValueError("truncated TEST [disp16],imm16")
            if (code[1]>>3)&7 != 0:raise ValueError("unsupported F7 group")
            return Insn("test_mem_imm",(disp,word(code,4)),ip,6)
        return Insn({0x0B:"or_ax_mem",0x33:"xor_ax_mem",0x23:"and_ax_mem"}[b],(disp,),ip,4)
    raise ValueError(f"unsupported/truncated opcode {b:02X} @ {ip:X}")

def decode_block(code:bytes,start_ip:int=0):
    out=[];p=0
    while p<len(code):
        x=decode_one(code[p:],start_ip+p);out.append(x);p+=x.size
    return out

def emit_c(insns,symbol="translated_block"):
    if not insns: raise ValueError("empty translation")
    by_ip={x.offset:i for i,x in enumerate(insns)}
    end=insns[-1].offset+insns[-1].size
    for x in insns:
        if x.op in ("jz","jmp") and x.args[0] not in by_ip and x.args[0]!=end:
            raise ValueError(f"branch target {x.args[0]:X} is not decoded")
        if x.op=="call_rel16":raise ValueError(f"CALL target {x.args[0]:X} requires guest call/segment semantics")
    L=["#include <stdint.h>","#include <stdlib.h>",
       "typedef struct { uint16_t ax,ip,sp; uint8_t zf,sf,pf,cf,of; uint8_t ds[65536]; } Guest16;",
       "static uint16_t rd(Guest16*s,uint16_t a){return (uint16_t)(s->ds[a]|((uint16_t)s->ds[(uint16_t)(a+1)]<<8));}",
       "static void wr(Guest16*s,uint16_t a,uint16_t v){s->ds[a]=(uint8_t)v;s->ds[(uint16_t)(a+1)]=(uint8_t)(v>>8);}",\n       "static void logic16(Guest16*s,uint16_t v){uint8_t b=(uint8_t)v;b^=b>>4;b&=15;s->zf=(v==0);s->sf=(v>>15)&1;s->pf=((0x9669u>>b)&1u)==0;s->cf=0;s->of=0;}",
       f"void {symbol}(Guest16*s){{","if(!s)abort();","goto L_%04X;"%insns[0].offset]
    for i,x in enumerate(insns):
        nxt=insns[i+1].offset if i+1<len(insns) else end
        L.append("L_%04X:"%x.offset)
        if x.op=="mov_ax_imm":L.append(f"s->ax=0x{x.args[0]:04X};goto L_{nxt:04X};")
        elif x.op=="load_ax":L.append(f"s->ax=rd(s,0x{x.args[0]:04X});goto L_{nxt:04X};")
        elif x.op=="store_ax":L.append(f"wr(s,0x{x.args[0]:04X},s->ax);goto L_{nxt:04X};")
        elif x.op=="or_imm":L.append(f"s->ax|=0x{x.args[0]:04X};logic16(s,s->ax);goto L_{nxt:04X};")
        elif x.op=="xor_imm":L.append(f"s->ax^=0x{x.args[0]:04X};logic16(s,s->ax);goto L_{nxt:04X};")
        elif x.op=="and_imm":L.append(f"s->ax&=0x{x.args[0]:04X};logic16(s,s->ax);goto L_{nxt:04X};")
        elif x.op=="test_imm":L.append(f"logic16(s,(uint16_t)(s->ax&0x{x.args[0]:04X}));goto L_{nxt:04X};")
        elif x.op=="test_mem_imm":L.append(f"logic16(s,(uint16_t)(rd(s,0x{x.args[0]:04X})&0x{x.args[1]:04X}));goto L_{nxt:04X};")
        elif x.op=="or_ax_mem":L.append(f"s->ax|=rd(s,0x{x.args[0]:04X});logic16(s,s->ax);goto L_{nxt:04X};")
        elif x.op=="xor_ax_mem":L.append(f"s->ax^=rd(s,0x{x.args[0]:04X});logic16(s,s->ax);goto L_{nxt:04X};")
        elif x.op=="and_ax_mem":L.append(f"s->ax&=rd(s,0x{x.args[0]:04X});logic16(s,s->ax);goto L_{nxt:04X};")
        elif x.op=="jz":L.append(f"if(s->zf)goto L_{x.args[0]:04X};else goto L_{nxt:04X};")
        elif x.op=="jmp":L.append(f"goto L_{x.args[0]:04X};")
        elif x.op=="ret":L.append("s->ip=rd(s,s->sp);s->sp=(uint16_t)(s->sp+2);return;")
        else:raise ValueError(f"unsupported codegen {x.op} at {x.offset:X}")
    L.append(f"L_{end:04X}: return;")
    return "\n".join(L)+ "\n"

def main():
    p=argparse.ArgumentParser();p.add_argument("input",type=Path);p.add_argument("-o","--output",type=Path,required=True)
    a=p.parse_args();ins=decode_block(a.input.read_bytes());a.output.write_text(emit_c(ins),encoding="utf-8")
    print(f"decoded {len(ins)} instructions; emitted {a.output}")
if __name__=="__main__":main()
