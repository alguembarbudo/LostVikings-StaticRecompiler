"""Independent semantic reference for the currently lifted x86-16 subset.
This is test/oracle support only; generated native code remains the AOT execution path.
"""
from dataclasses import dataclass, field

@dataclass
class State16:
    ax:int=0
    ip:int=0
    sp:int=0
    zf:int=0
    sf:int=0
    pf:int=0
    cf:int=0
    of:int=0
    ds:bytearray=field(default_factory=lambda:bytearray(65536))

def read16(s,a):
    a &= 0xffff
    return s.ds[a] | (s.ds[(a+1)&0xffff] << 8)

def write16(s,a,v):
    a &= 0xffff;v &= 0xffff
    s.ds[a]=v&255;s.ds[(a+1)&0xffff]=(v>>8)&255

def logic_flags(s,v):
    v &= 0xffff
    s.zf=int(v==0);s.sf=(v>>15)&1
    s.pf=int((v&255).bit_count()%2==0)
    s.cf=0;s.of=0

def step(s,ins):
    op=ins.op;a=ins.args
    if op=="mov_ax_imm":s.ax=a[0]
    elif op=="load_ax":s.ax=read16(s,a[0])
    elif op=="store_ax":write16(s,a[0],s.ax)
    elif op=="test_imm":logic_flags(s,s.ax&a[0])
    elif op=="test_mem_imm":logic_flags(s,read16(s,a[0])&a[1])
    elif op=="or_imm":s.ax=(s.ax|a[0])&0xffff;logic_flags(s,s.ax)
    elif op=="xor_imm":s.ax=(s.ax^a[0])&0xffff;logic_flags(s,s.ax)
    elif op=="and_imm":s.ax=(s.ax&a[0])&0xffff;logic_flags(s,s.ax)
    elif op=="or_ax_mem":s.ax=(s.ax|read16(s,a[0]))&0xffff;logic_flags(s,s.ax)
    elif op=="xor_ax_mem":s.ax=(s.ax^read16(s,a[0]))&0xffff;logic_flags(s,s.ax)
    elif op=="and_ax_mem":s.ax=(s.ax&read16(s,a[0]))&0xffff;logic_flags(s,s.ax)
    elif op=="jz":s.ip=a[0] if s.zf else (ins.offset+ins.size)&0xffff
    elif op=="jmp":s.ip=a[0]
    elif op=="ret":s.ip=read16(s,s.sp);s.sp=(s.sp+2)&0xffff
    elif op=="call_rel16":raise NotImplementedError("near CALL needs verified CS/stack ABI")
    else:raise NotImplementedError(f"unsupported semantic op: {op}")
    if op not in ("jz","jmp","ret"):s.ip=(ins.offset+ins.size)&0xffff
    return s
