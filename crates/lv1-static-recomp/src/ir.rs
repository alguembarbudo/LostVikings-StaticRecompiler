use crate::decoder::{DecodedInstr, Instr, X86Reg16};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IrOp {
    MovAxImm16(u16),
    LoadAxMem16 { addr: u16 },   // AX = *(u16*)mem[addr] (DS:addr abstracted)
    StoreAxMem16 { addr: u16 },  // *(u16*)mem[addr] = AX
    StoreImm16 { addr: u16, imm: u16 }, // *(u16*)mem[addr] = imm16
    StoreImm8 { addr: u16, imm: u8 },   // *(u8*)mem[addr] = imm8
    TestMemImm16 { addr: u16, imm: u16 }, // sets flags from mem&imm
    OrAxMem16 { addr: u16 },
    XorAxMem16 { addr: u16 },
    AndAxMem16 { addr: u16 },
    Jz { target_offset: u16, fallthrough_offset: u16 },
    CallRel16 { target_offset: u16, return_offset: u16 },
    RetNear,
    Cli,
    Sti,
    Clc,
    Stc,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IrInstr {
    pub source_offset: u16,
    pub source_len: u16,
    pub op: IrOp,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IrProgram {
    pub start_offset: u16,
    pub instrs: Vec<IrInstr>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LowerError {
    pub offset: u16,
    pub reason: String,
}

impl std::fmt::Display for LowerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "lowering error at 0x{:04X}: {}", self.offset, self.reason)
    }
}
impl std::error::Error for LowerError {}

pub fn lower(decoded: &[DecodedInstr]) -> Result<IrProgram, LowerError> {
    if decoded.is_empty() { return Err(LowerError{offset:0, reason:"empty decoded stream".into()}); }
    let start_offset = decoded[0].offset;
    let mut instrs = Vec::with_capacity(decoded.len());
    for d in decoded {
        let op = match &d.instr {
            Instr::MovRegImm16 { reg: X86Reg16::AX, imm } => IrOp::MovAxImm16(*imm),
            Instr::MovRegMemAbs16 { reg: X86Reg16::AX, addr } => IrOp::LoadAxMem16 { addr: *addr },
            Instr::MovMemAbsReg16 { addr, reg: X86Reg16::AX } => IrOp::StoreAxMem16 { addr: *addr },
            Instr::MovMemAbsImm16 { addr, imm } => IrOp::StoreImm16 { addr: *addr, imm: *imm },
            Instr::MovMemAbsImm8 { addr, imm } => IrOp::StoreImm8 { addr: *addr, imm: *imm },
            Instr::TestMemAbsImm16 { addr, imm } => IrOp::TestMemImm16 { addr: *addr, imm: *imm },
            Instr::OrRegMemAbs16 { reg: X86Reg16::AX, addr } => IrOp::OrAxMem16 { addr: *addr },
            Instr::XorRegMemAbs16 { reg: X86Reg16::AX, addr } => IrOp::XorAxMem16 { addr: *addr },
            Instr::AndRegMemAbs16 { reg: X86Reg16::AX, addr } => IrOp::AndAxMem16 { addr: *addr },
            Instr::JzRel8 { target, .. } => IrOp::Jz { target_offset: *target, fallthrough_offset: d.offset.wrapping_add(d.len) },
            Instr::CallRel16 { target, return_ip, .. } => IrOp::CallRel16 { target_offset: *target, return_offset: *return_ip },
            Instr::RetNear => IrOp::RetNear,
            Instr::Cli => IrOp::Cli,
            Instr::Sti => IrOp::Sti,
            Instr::Clc => IrOp::Clc,
            Instr::Stc => IrOp::Stc,
        };
        instrs.push(IrInstr { source_offset: d.offset, source_len: d.len, op });
    }
    Ok(IrProgram { start_offset, instrs })
}
