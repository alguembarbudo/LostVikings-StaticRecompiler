use crate::decoder::{DecodedInstr, Instr, X86Reg16};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reg16 { AX, CX, DX, BX, SP, BP, SI, DI }
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reg8 { AL, CL, DL, BL, AH, CH, DH, BH }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cond { O, No, B, Nb, E, Ne, Be, A, S, Ns, P, Np, L, Ge, Le, G }


#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ea {
    BxSi, BxDi, BpSi, BpDi, Si, Di, Disp16(u16), Bx, Bp,
    BxSiDisp(i16), BxDiDisp(i16), BpSiDisp(i16), BpDiDisp(i16), SiDisp(i16), DiDisp(i16), BpDisp(i16), BxDisp(i16),
}


#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IrOp {
    MovAxImm16(u16),
    LoadAxMem16 { addr: u16 },   // AX = *(u16*)mem[addr] (DS:addr abstracted)
    StoreAxMem16 { addr: u16 },  // *(u16*)mem[addr] = AX
    MovRegImm16 { reg: Reg16, imm: u16 },
    LoadRegMem16 { reg: Reg16, addr: u16 },
    StoreRegMem16 { addr: u16, reg: Reg16 },
    MovRegReg16 { dst: Reg16, src: Reg16 },
    MovReg8Reg8 { dst: Reg8, src: Reg8 },
    StoreImm16 { addr: u16, imm: u16 }, // *(u16*)mem[addr] = imm16
    StoreImm8 { addr: u16, imm: u8 },   // *(u8*)mem[addr] = imm8
    TestMemImm16 { addr: u16, imm: u16 }, // sets flags from mem&imm
    TestAlImm8 { imm: u8 },
    TestReg8Imm8 { reg: Reg8, imm: u8 },
    TestReg8Reg8 { dst: Reg8, src: Reg8 },
    AndAlImm8 { imm: u8 },
    XorReg8Imm8 { reg: Reg8, imm: u8 },
    NotReg8 { reg: Reg8 },
    InAlDx,
    OutDxAl,
    OrAxMem16 { addr: u16 },
    XorAxMem16 { addr: u16 },
    AndAxMem16 { addr: u16 },
    Jz { target_offset: u16, fallthrough_offset: u16 },
    Jne { target_offset: u16, fallthrough_offset: u16 },
    Jcxz { target_offset: u16, fallthrough_offset: u16 },
    Loope { target_offset: u16, fallthrough_offset: u16 },
    Jmp { target_offset: u16 },
    CmpAxImm16 { imm: u16 },
    CmpAlImm8 { imm: u8 },
    TestAxImm16 { imm: u16 },
    MovReg8Imm8 { reg: Reg8, imm: u8 },
    PushReg16 { reg: Reg16 },
    PopReg16 { reg: Reg16 },
    PushSeg { seg: u8 },
    PopSeg { seg: u8 },
    NotReg16 { reg: Reg16 },
    TestMem8Imm8 { addr: u16, imm: u8 },
    MovSregToReg16 { dst: Reg16, sreg: u8 },
    MovReg16ToSreg { sreg: u8, src: Reg16 },
    ShiftReg16Imm8 { reg: Reg16, op: u8, count: u8 },
    ShiftReg16Cl { reg: Reg16, op: u8 },
    AluReg16Imm { reg: Reg16, op: u8, imm: u16 },
    AluReg8Imm { reg: Reg8, op: u8, imm: u8 },
    ShiftReg8Imm8 { reg: Reg8, op: u8, count: u8 },
    ShiftReg8Cl { reg: Reg8, op: u8 },
    ShiftEa16Imm8 { ea: Ea, op: u8, count: u8 },
    ShiftEa16Cl { ea: Ea, op: u8 },
    ShiftEa8Imm8 { ea: Ea, op: u8, count: u8 },
    ShiftEa8Cl { ea: Ea, op: u8 },
    AluEa16Imm { ea: Ea, op: u8, imm: u16 },
    AluEa8Imm { ea: Ea, op: u8, imm: u8 },
    MovEa16ToSreg { sreg: u8, ea: Ea },
    MovSregToEa16 { ea: Ea, sreg: u8 },

    LoadReg16Ea { dst: Reg16, ea: Ea },
    StoreEaReg16 { ea: Ea, src: Reg16 },
    LoadReg8Ea { dst: Reg8, ea: Ea },
    StoreEaReg8 { ea: Ea, src: Reg8 },
    StoreEaImm16 { ea: Ea, imm: u16 },
    StoreEaImm8 { ea: Ea, imm: u8 },
    LoadAlMem16 { addr: u16 },
    StoreMem16Al { addr: u16 },
    TestEaReg8 { ea: Ea, src: Reg8 },
    TestReg16Reg16 { dst: Reg16, src: Reg16 },
    TestEaReg16 { ea: Ea, src: Reg16 },
    TestEa16Imm16 { ea: Ea, imm: u16 },
    TestEa8Imm8 { ea: Ea, imm: u8 },
    NotEa16 { ea: Ea },
    NotEa8 { ea: Ea },
    IncReg16 { reg: Reg16 },
    DecReg16 { reg: Reg16 },
    IncReg8 { reg: Reg8 },
    DecReg8 { reg: Reg8 },
    IncEa16 { ea: Ea },
    DecEa16 { ea: Ea },
    IncEa8 { ea: Ea },
    DecEa8 { ea: Ea },
    PushEa16 { ea: Ea },
    AluReg16Reg16 { op: u8, dst: Reg16, src: Reg16 },
    AluEa16Reg16 { op: u8, ea: Ea, src: Reg16 },
    AluReg16Ea16 { op: u8, dst: Reg16, ea: Ea },
    AluAxImm16 { op: u8, imm: u16 },
    AluReg8Reg8 { op: u8, dst: Reg8, src: Reg8 },
    AluEa8Reg8 { op: u8, ea: Ea, src: Reg8 },
    AluReg8Ea8 { op: u8, dst: Reg8, ea: Ea },
    AluAlImm8 { op: u8, imm: u8 },
    IntImm8 { imm: u8 },
    CallFar { off: u16, seg: u16 },
    CallFarConst { target_offset: u16, return_offset: u16, seg: u16, off: u16 },
    RetFar,
    Iret,
    Cld,
    Std,
    LeaReg16Ea { dst: Reg16, ea: Ea },
    Jcc { cond: Cond, target_offset: u16, fallthrough_offset: u16 },
    StringOp { name: &'static str },
    Movs { w: bool, rep: bool },
    Stos { w: bool, rep: bool },
    Lods { w: bool, rep: bool },
    Scas { w: bool, rep: bool },
    Cmps { w: bool, rep: bool },
    Les { dst: Reg16, ea: Ea },
    Lds { dst: Reg16, ea: Ea },
    ImulRegRegImm16 { dst: Reg16, src: Reg16, imm: u16 },
    ImulRegEaImm16 { dst: Reg16, ea: Ea, imm: u16 },
    Cbw,
    Cwd,
    XchgReg16Reg16 { dst: Reg16, src: Reg16 },
    XchgEa16Reg16 { ea: Ea, reg: Reg16 },
    Lahf, Sahf, Cmc, Xlat,
    Leave,
    Pushf, Popf,
    Aam { imm: u8 },
    Aad { imm: u8 },
    Pusha, Popa, Wait, Hlt,
    ImulRegReg16 { dst: Reg16, src: Reg16 },
    ImulRegEa16 { dst: Reg16, ea: Ea },
    SegOverride { seg: u8, inner: Box<IrOp> },
    Nop,
    Unsupported { name: &'static str },
    PushImm16 { imm: u16 },
    PushImm8 { imm: i8 },
    PopRm16Reg { reg: Reg16 },
    PopRm16Mem { ea: Ea },
    Loopne { target_offset: u16, fallthrough_offset: u16 },
    Loop { target_offset: u16, fallthrough_offset: u16 },
    InAxDx,
    OutDxAx,
    InAlImm8 { imm: u8 },
    InAxImm8 { imm: u8 },
    OutImm8Al { imm: u8 },
    OutImm8Ax { imm: u8 },
    XchgReg8Reg8 { dst: Reg8, src: Reg8 },
    XchgEa8Reg8 { ea: Ea, reg: Reg8 },
    MovzxReg16Rm8Reg { dst: Reg16, src: Reg8 },
    MovzxReg16Rm8Mem { dst: Reg16, ea: Ea },
    MovzxReg16Rm16Reg { dst: Reg16, src: Reg16 },
    MovzxReg16Rm16Mem { dst: Reg16, ea: Ea },
    MovsxReg16Rm8Reg { dst: Reg16, src: Reg8 },
    MovsxReg16Rm8Mem { dst: Reg16, ea: Ea },
    MovsxReg16Rm16Reg { dst: Reg16, src: Reg16 },
    MovsxReg16Rm16Mem { dst: Reg16, ea: Ea },
    UnaryReg16 { op: u8, reg: Reg16 },
    UnaryEa16 { op: u8, ea: Ea },
    UnaryReg8 { op: u8, reg: Reg8 },
    UnaryEa8 { op: u8, ea: Ea },
    CallEa16 { ea: Ea },
    CallReg16 { reg: Reg16 },
    JmpEa16 { ea: Ea },
    JmpReg16 { reg: Reg16 },

















    CallRel16 { target_offset: u16, return_offset: u16 },
    RetNear,
    RetImm16 { imm: u16 },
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
        let map_reg = |r: &X86Reg16| -> Reg16 {
            match r { X86Reg16::AX=>Reg16::AX, X86Reg16::CX=>Reg16::CX, X86Reg16::DX=>Reg16::DX, X86Reg16::BX=>Reg16::BX, X86Reg16::SP=>Reg16::SP, X86Reg16::BP=>Reg16::BP, X86Reg16::SI=>Reg16::SI, X86Reg16::DI=>Reg16::DI }
        };
        let map_reg8 = |r: &crate::decoder::X86Reg8| -> Reg8 {
            match r { crate::decoder::X86Reg8::AL=>Reg8::AL, crate::decoder::X86Reg8::CL=>Reg8::CL, crate::decoder::X86Reg8::DL=>Reg8::DL, crate::decoder::X86Reg8::BL=>Reg8::BL, crate::decoder::X86Reg8::AH=>Reg8::AH, crate::decoder::X86Reg8::CH=>Reg8::CH, crate::decoder::X86Reg8::DH=>Reg8::DH, crate::decoder::X86Reg8::BH=>Reg8::BH }
        };
        let map_ea = |e: &crate::decoder::Ea16| -> Ea {
            match e {
                crate::decoder::Ea16::BxSi=>Ea::BxSi, crate::decoder::Ea16::BxDi=>Ea::BxDi, crate::decoder::Ea16::BpSi=>Ea::BpSi, crate::decoder::Ea16::BpDi=>Ea::BpDi,
                crate::decoder::Ea16::Si=>Ea::Si, crate::decoder::Ea16::Di=>Ea::Di, crate::decoder::Ea16::Disp16(a)=>Ea::Disp16(*a), crate::decoder::Ea16::Bx=>Ea::Bx, crate::decoder::Ea16::Bp=>Ea::Bp,
                crate::decoder::Ea16::BxSiDisp(d)=>Ea::BxSiDisp(*d), crate::decoder::Ea16::BxDiDisp(d)=>Ea::BxDiDisp(*d), crate::decoder::Ea16::BpSiDisp(d)=>Ea::BpSiDisp(*d), crate::decoder::Ea16::BpDiDisp(d)=>Ea::BpDiDisp(*d),
                crate::decoder::Ea16::SiDisp(d)=>Ea::SiDisp(*d), crate::decoder::Ea16::DiDisp(d)=>Ea::DiDisp(*d), crate::decoder::Ea16::BpDisp(d)=>Ea::BpDisp(*d), crate::decoder::Ea16::BxDisp(d)=>Ea::BxDisp(*d),
            }
        };

        let op = match &d.instr {
            Instr::MovRegImm16 { reg: X86Reg16::AX, imm } => IrOp::MovAxImm16(*imm),
            Instr::MovRegImm16 { reg, imm } => IrOp::MovRegImm16 { reg: map_reg(reg), imm: *imm },
            Instr::MovRegMemAbs16 { reg: X86Reg16::AX, addr } => IrOp::LoadAxMem16 { addr: *addr },
            Instr::MovRegMemAbs16 { reg, addr } => IrOp::LoadRegMem16 { reg: map_reg(reg), addr: *addr },
            Instr::MovMemAbsReg16 { addr, reg: X86Reg16::AX } => IrOp::StoreAxMem16 { addr: *addr },
            Instr::MovMemAbsReg16 { addr, reg } => IrOp::StoreRegMem16 { addr: *addr, reg: map_reg(reg) },
            Instr::MovRegReg16 { dst, src } => IrOp::MovRegReg16 { dst: map_reg(dst), src: map_reg(src) },
            Instr::MovReg8Reg8 { dst, src } => IrOp::MovReg8Reg8 { dst: map_reg8(dst), src: map_reg8(src) },
            Instr::MovMemAbsImm16 { addr, imm } => IrOp::StoreImm16 { addr: *addr, imm: *imm },
            Instr::MovMemAbsImm8 { addr, imm } => IrOp::StoreImm8 { addr: *addr, imm: *imm },
            Instr::MovAlMoffs16 { addr } => IrOp::LoadAlMem16 { addr: *addr },
            Instr::MovMoffs16Al { addr } => IrOp::StoreMem16Al { addr: *addr },
            Instr::MovR16Rm16 { dst, rm } => match rm {
                crate::decoder::Rm16::Reg(src) => IrOp::MovRegReg16 { dst: map_reg(dst), src: map_reg(src) },
                crate::decoder::Rm16::Mem(ea) => match ea {
                    crate::decoder::Ea16::Disp16(addr) => IrOp::LoadRegMem16 { reg: map_reg(dst), addr: *addr },
                    _ => IrOp::LoadReg16Ea { dst: map_reg(dst), ea: map_ea(ea) },
                }
            },
            Instr::MovRm16R16 { rm, src } => match rm {
                crate::decoder::Rm16::Reg(dst) => IrOp::MovRegReg16 { dst: map_reg(dst), src: map_reg(src) },
                crate::decoder::Rm16::Mem(ea) => match ea {
                    crate::decoder::Ea16::Disp16(addr) => IrOp::StoreRegMem16 { addr: *addr, reg: map_reg(src) },
                    _ => IrOp::StoreEaReg16 { ea: map_ea(ea), src: map_reg(src) },
                }
            },
            Instr::MovR8Rm8 { dst, rm } => match rm {
                crate::decoder::Rm8::Reg(src) => IrOp::MovReg8Reg8 { dst: map_reg8(dst), src: map_reg8(src) },
                crate::decoder::Rm8::Mem(ea) => match ea {
                    crate::decoder::Ea16::Disp16(addr) => IrOp::LoadReg8Ea { dst: map_reg8(dst), ea: Ea::Disp16(*addr) },
                    _ => IrOp::LoadReg8Ea { dst: map_reg8(dst), ea: map_ea(ea) },
                }
            },
            Instr::MovRm8R8 { rm, src } => match rm {
                crate::decoder::Rm8::Reg(dst) => IrOp::MovReg8Reg8 { dst: map_reg8(dst), src: map_reg8(src) },
                crate::decoder::Rm8::Mem(ea) => match ea {
                    crate::decoder::Ea16::Disp16(addr) => IrOp::StoreEaReg8 { ea: Ea::Disp16(*addr), src: map_reg8(src) },
                    _ => IrOp::StoreEaReg8 { ea: map_ea(ea), src: map_reg8(src) },
                }
            },
            Instr::TestRm8Reg8 { ea, src } => IrOp::TestEaReg8 { ea: map_ea(ea), src: map_reg8(src) },
            Instr::TestRm16Reg16 { dst, src } => IrOp::TestReg16Reg16 { dst: map_reg(dst), src: map_reg(src) },
            Instr::TestRm16Reg16Mem { ea, src } => IrOp::TestEaReg16 { ea: map_ea(ea), src: map_reg(src) },
            Instr::MovRm8Imm8 { rm, imm } => match rm {
                crate::decoder::Rm8::Mem(crate::decoder::Ea16::Disp16(addr)) => IrOp::StoreImm8 { addr: *addr, imm: *imm },
                crate::decoder::Rm8::Mem(ea) => IrOp::StoreEaImm8 { ea: map_ea(ea), imm: *imm },
                crate::decoder::Rm8::Reg(reg) => IrOp::MovReg8Imm8 { reg: map_reg8(reg), imm: *imm },
            },
            Instr::MovRm16Imm16 { rm, imm } => match rm {
                crate::decoder::Rm16::Mem(crate::decoder::Ea16::Disp16(addr)) => IrOp::StoreImm16 { addr: *addr, imm: *imm },
                crate::decoder::Rm16::Mem(ea) => IrOp::StoreEaImm16 { ea: map_ea(ea), imm: *imm },
                crate::decoder::Rm16::Reg(reg) => IrOp::MovRegImm16 { reg: map_reg(reg), imm: *imm },
            },
            Instr::TestMemAbsImm16 { addr, imm } => IrOp::TestMemImm16 { addr: *addr, imm: *imm },
            Instr::TestAlImm8 { imm } => IrOp::TestAlImm8 { imm: *imm },
            Instr::TestReg8Imm8 { reg, imm } => IrOp::TestReg8Imm8 { reg: map_reg8(reg), imm: *imm },
            Instr::TestReg8Reg8 { dst, src } => IrOp::TestReg8Reg8 { dst: map_reg8(dst), src: map_reg8(src) },
            Instr::AndAlImm8 { imm } => IrOp::AndAlImm8 { imm: *imm },
            Instr::XorReg8Imm8 { reg, imm } => IrOp::XorReg8Imm8 { reg: map_reg8(reg), imm: *imm },
            Instr::NotReg8 { reg } => IrOp::NotReg8 { reg: map_reg8(reg) },
            Instr::InAlDx => IrOp::InAlDx,
            Instr::OutDxAl => IrOp::OutDxAl,
            Instr::OrRegMemAbs16 { reg: X86Reg16::AX, addr } => IrOp::OrAxMem16 { addr: *addr },
            Instr::XorRegMemAbs16 { reg: X86Reg16::AX, addr } => IrOp::XorAxMem16 { addr: *addr },
            Instr::AndRegMemAbs16 { reg: X86Reg16::AX, addr } => IrOp::AndAxMem16 { addr: *addr },
            Instr::OrRegMemAbs16 { .. } | Instr::XorRegMemAbs16 { .. } | Instr::AndRegMemAbs16 { .. } => {
                return Err(LowerError{offset:d.offset, reason:"ALU op with unsupported reg (only AX supported)".into()});
            }
            Instr::JzRel8 { target, .. } => IrOp::Jz { target_offset: *target, fallthrough_offset: d.offset.wrapping_add(d.len) },
            Instr::JneRel8 { target, .. } => IrOp::Jne { target_offset: *target, fallthrough_offset: d.offset.wrapping_add(d.len) },
            Instr::JcxzRel8 { target, .. } => IrOp::Jcxz { target_offset: *target, fallthrough_offset: d.offset.wrapping_add(d.len) },
            Instr::LoopeRel8 { target, .. } => IrOp::Loope { target_offset: *target, fallthrough_offset: d.offset.wrapping_add(d.len) },
            Instr::JmpRel8 { target, .. } => IrOp::Jmp { target_offset: *target },
            Instr::CmpAxImm16 { imm } => IrOp::CmpAxImm16 { imm: *imm },
            Instr::CmpAlImm8 { imm } => IrOp::CmpAlImm8 { imm: *imm },
            Instr::TestAxImm16 { imm } => IrOp::TestAxImm16 { imm: *imm },
            Instr::MovReg8Imm8 { reg, imm } => IrOp::MovReg8Imm8 { reg: map_reg8(reg), imm: *imm },
            Instr::PushReg16 { reg } => IrOp::PushReg16 { reg: map_reg(reg) },
            Instr::PopReg16 { reg } => IrOp::PopReg16 { reg: map_reg(reg) },
            Instr::PushSeg { seg } => if *seg <= 5 { IrOp::PushSeg { seg: *seg } } else { IrOp::Unsupported { name: "PUSH seg invalid" } },
            Instr::PopSeg { seg } => if *seg <= 5 { IrOp::PopSeg { seg: *seg } } else { IrOp::Unsupported { name: "POP seg invalid" } },
            Instr::NotReg16 { reg } => IrOp::NotReg16 { reg: map_reg(reg) },
            Instr::TestRm16Imm16 { rm: crate::decoder::Rm16::Reg(reg), imm } if matches!(reg, crate::decoder::X86Reg16::AX) => IrOp::TestAxImm16 { imm: *imm },
            Instr::TestRm16Imm16 { rm: crate::decoder::Rm16::Reg(_), .. } => IrOp::Unsupported { name: "TEST r16,imm16 non-AX form" },
            Instr::TestRm16Imm16 { rm: crate::decoder::Rm16::Mem(crate::decoder::Ea16::Disp16(addr)), imm } => IrOp::TestMemImm16 { addr: *addr, imm: *imm },
            Instr::TestRm16Imm16 { rm: crate::decoder::Rm16::Mem(ea), imm } => IrOp::TestEa16Imm16 { ea: map_ea(ea), imm: *imm },
            Instr::TestRm8Imm8 { rm: crate::decoder::Rm8::Reg(reg), imm } => IrOp::TestReg8Imm8 { reg: map_reg8(reg), imm: *imm },
            Instr::TestRm8Imm8 { rm: crate::decoder::Rm8::Mem(crate::decoder::Ea16::Disp16(addr)), imm } => IrOp::TestMem8Imm8 { addr: *addr, imm: *imm },
            Instr::TestRm8Imm8 { rm: crate::decoder::Rm8::Mem(ea), imm } => IrOp::TestEa8Imm8 { ea: map_ea(ea), imm: *imm },
            Instr::NotRm8 { rm: crate::decoder::Rm8::Reg(reg) } => IrOp::NotReg8 { reg: map_reg8(reg) },
            Instr::NotRm8 { rm: crate::decoder::Rm8::Mem(ea) } => IrOp::NotEa8 { ea: map_ea(ea) },
            Instr::NotRm16 { rm: crate::decoder::Rm16::Reg(reg) } => IrOp::NotReg16 { reg: map_reg(reg) },
            Instr::NotRm16 { rm: crate::decoder::Rm16::Mem(ea) } => IrOp::NotEa16 { ea: map_ea(ea) },
            Instr::IncRm16 { rm: crate::decoder::Rm16::Reg(reg) } => IrOp::IncReg16 { reg: map_reg(reg) },
            Instr::IncRm16 { rm: crate::decoder::Rm16::Mem(ea) } => IrOp::IncEa16 { ea: map_ea(ea) },
            Instr::DecRm16 { rm: crate::decoder::Rm16::Reg(reg) } => IrOp::DecReg16 { reg: map_reg(reg) },
            Instr::DecRm16 { rm: crate::decoder::Rm16::Mem(ea) } => IrOp::DecEa16 { ea: map_ea(ea) },
            Instr::IncRm8 { rm: crate::decoder::Rm8::Reg(reg) } => IrOp::IncReg8 { reg: map_reg8(reg) },
            Instr::IncRm8 { rm: crate::decoder::Rm8::Mem(ea) } => IrOp::IncEa8 { ea: map_ea(ea) },
            Instr::DecRm8 { rm: crate::decoder::Rm8::Reg(reg) } => IrOp::DecReg8 { reg: map_reg8(reg) },
            Instr::DecRm8 { rm: crate::decoder::Rm8::Mem(ea) } => IrOp::DecEa8 { ea: map_ea(ea) },
            Instr::PushRm16 { rm: crate::decoder::Rm16::Reg(reg) } => IrOp::PushReg16 { reg: map_reg(reg) },
            Instr::PushRm16 { rm: crate::decoder::Rm16::Mem(ea) } => IrOp::PushEa16 { ea: map_ea(ea) },
            Instr::AluAxImm16 { op, imm } => IrOp::AluAxImm16 { op: *op, imm: *imm },
            Instr::AluRm16Reg16 { op, rm, reg } => match rm {
                crate::decoder::Rm16::Reg(dst) => IrOp::AluReg16Reg16 { op:*op, dst: map_reg(dst), src: map_reg(reg) },
                crate::decoder::Rm16::Mem(ea) => IrOp::AluEa16Reg16 { op:*op, ea: map_ea(ea), src: map_reg(reg) },
            },
            Instr::AluReg16Rm16 { op, dst, rm } => match rm {
                crate::decoder::Rm16::Reg(src) => IrOp::AluReg16Reg16 { op:*op, dst: map_reg(dst), src: map_reg(src) },
                crate::decoder::Rm16::Mem(crate::decoder::Ea16::Disp16(addr)) => {
                    // preserve legacy IR shapes used by existing tests
                    match (*op, dst) {
                        (1, crate::decoder::X86Reg16::AX) => IrOp::OrAxMem16 { addr: *addr },
                        (4, crate::decoder::X86Reg16::AX) => IrOp::AndAxMem16 { addr: *addr },
                        (6, crate::decoder::X86Reg16::AX) => IrOp::XorAxMem16 { addr: *addr },
                        _ => IrOp::AluReg16Ea16 { op:*op, dst: map_reg(dst), ea: Ea::Disp16(*addr) },
                    }
                }
                crate::decoder::Rm16::Mem(ea) => IrOp::AluReg16Ea16 { op:*op, dst: map_reg(dst), ea: map_ea(ea) },
            },
            Instr::AluRm8Reg8 { op, rm, reg } => match rm {
                crate::decoder::Rm8::Reg(dst) => IrOp::AluReg8Reg8 { op:*op, dst: map_reg8(dst), src: map_reg8(reg) },
                crate::decoder::Rm8::Mem(ea) => IrOp::AluEa8Reg8 { op:*op, ea: map_ea(ea), src: map_reg8(reg) },
            },
            Instr::AluReg8Rm8 { op, dst, rm } => match rm {
                crate::decoder::Rm8::Reg(src) => IrOp::AluReg8Reg8 { op:*op, dst: map_reg8(dst), src: map_reg8(src) },
                crate::decoder::Rm8::Mem(ea) => IrOp::AluReg8Ea8 { op:*op, dst: map_reg8(dst), ea: map_ea(ea) },
            },
            Instr::AluAlImm8 { op, imm } => IrOp::AluAlImm8 { op:*op, imm:*imm },
            Instr::IntImm8 { imm } => IrOp::IntImm8 { imm:*imm },
            Instr::CallFar { off, seg } => {
                let linear = ((*seg as u32) << 4) + (*off as u32);
                if linear <= (u16::MAX as u32) {
                    IrOp::CallFarConst { target_offset: linear as u16, return_offset: d.offset.wrapping_add(d.len), seg:*seg, off:*off }
                } else {
                    IrOp::CallFar { off:*off, seg:*seg }
                }
            },
            Instr::RetFar => IrOp::RetFar,
            Instr::Iret => IrOp::Iret,
            Instr::Cld => IrOp::Cld,
            Instr::Std => IrOp::Std,
            Instr::LeaReg16Ea { dst, ea } => IrOp::LeaReg16Ea { dst: map_reg(dst), ea: map_ea(ea) },
            Instr::JccNear16 { cond, target, .. } => {
                let c = match cond { 0=>Cond::O,1=>Cond::No,2=>Cond::B,3=>Cond::Nb,4=>Cond::E,5=>Cond::Ne,6=>Cond::Be,7=>Cond::A,8=>Cond::S,9=>Cond::Ns,10=>Cond::P,11=>Cond::Np,12=>Cond::L,13=>Cond::Ge,14=>Cond::Le,15=>Cond::G,_=>return Err(LowerError{offset:d.offset, reason:"bad cond".into()}) };
                IrOp::Jcc { cond:c, target_offset:*target, fallthrough_offset: d.offset.wrapping_add(d.len) }
            }
            Instr::Movsb => IrOp::Movs { w:false, rep:false },
            Instr::Movsw => IrOp::Movs { w:true, rep:false },
            Instr::Stosb => IrOp::Stos { w:false, rep:false },
            Instr::Stosw => IrOp::Stos { w:true, rep:false },
            Instr::Lodsb => IrOp::Lods { w:false, rep:false },
            Instr::Lodsw => IrOp::Lods { w:true, rep:false },
            Instr::Scasb => IrOp::Scas { w:false, rep:false },
            Instr::Scasw => IrOp::Scas { w:true, rep:false },
            Instr::RepStosb => IrOp::Stos { w:false, rep:true },
            Instr::RepStosw => IrOp::Stos { w:true, rep:true },
            Instr::RepMovsb => IrOp::Movs { w:false, rep:true },
            Instr::RepMovsw => IrOp::Movs { w:true, rep:true },
            Instr::Cmpsb => IrOp::Cmps { w:false, rep:false },
            Instr::Cmpsw => IrOp::Cmps { w:true, rep:false },
            Instr::SegOverride { seg, inner } => {
                let inner_d = DecodedInstr { offset: d.offset, len: d.len, bytes: d.bytes.clone(), instr: (**inner).clone() };
                let inner_prog = lower(std::slice::from_ref(&inner_d))?;
                let inner_op = inner_prog.instrs.into_iter().next()
                    .ok_or_else(|| LowerError{offset:d.offset, reason:"empty seg-override inner lowering".into()})?.op;
                IrOp::SegOverride { seg:*seg, inner: Box::new(inner_op) }
            },
            Instr::Nop => IrOp::Nop,
            Instr::IncReg16 { reg } => IrOp::IncReg16 { reg: map_reg(reg) },
            Instr::DecReg16 { reg } => IrOp::DecReg16 { reg: map_reg(reg) },
            Instr::JmpRel16 { target, .. } => IrOp::Jmp { target_offset: *target },
            Instr::PushImm16 { imm } => IrOp::PushImm16 { imm:*imm },
            Instr::PushImm8 { imm } => IrOp::PushImm8 { imm:*imm },
            Instr::PopRm16 { rm: crate::decoder::Rm16::Reg(reg) } => IrOp::PopRm16Reg { reg: map_reg(reg) },
            Instr::PopRm16 { rm: crate::decoder::Rm16::Mem(ea) } => IrOp::PopRm16Mem { ea: map_ea(ea) },
            Instr::LoopneRel8 { target, .. } => IrOp::Loopne { target_offset:*target, fallthrough_offset: d.offset.wrapping_add(d.len) },
            Instr::LoopRel8 { target, .. } => IrOp::Loop { target_offset:*target, fallthrough_offset: d.offset.wrapping_add(d.len) },
            Instr::InAlImm8 { imm } => IrOp::InAlImm8 { imm:*imm },
            Instr::InAxImm8 { imm } => IrOp::InAxImm8 { imm:*imm },
            Instr::InAxDx => IrOp::InAxDx,
            Instr::OutImm8Al { imm } => IrOp::OutImm8Al { imm:*imm },
            Instr::OutImm8Ax { imm } => IrOp::OutImm8Ax { imm:*imm },
            Instr::OutDxAx => IrOp::OutDxAx,
            Instr::XchgRm8Reg8 { rm: crate::decoder::Rm8::Reg(r), reg } => IrOp::XchgReg8Reg8 { dst: map_reg8(r), src: map_reg8(reg) },
            Instr::XchgRm8Reg8 { rm: crate::decoder::Rm8::Mem(ea), reg } => IrOp::XchgEa8Reg8 { ea: map_ea(ea), reg: map_reg8(reg) },
            Instr::MovzxReg16Rm8 { dst, rm: crate::decoder::Rm8::Reg(src) } => IrOp::MovzxReg16Rm8Reg { dst: map_reg(dst), src: map_reg8(src) },
            Instr::MovzxReg16Rm8 { dst, rm: crate::decoder::Rm8::Mem(ea) } => IrOp::MovzxReg16Rm8Mem { dst: map_reg(dst), ea: map_ea(ea) },
            Instr::MovzxReg16Rm16 { dst, rm: crate::decoder::Rm16::Reg(src) } => IrOp::MovzxReg16Rm16Reg { dst: map_reg(dst), src: map_reg(src) },
            Instr::MovzxReg16Rm16 { dst, rm: crate::decoder::Rm16::Mem(ea) } => IrOp::MovzxReg16Rm16Mem { dst: map_reg(dst), ea: map_ea(ea) },
            Instr::MovsxReg16Rm8 { dst, rm: crate::decoder::Rm8::Reg(src) } => IrOp::MovsxReg16Rm8Reg { dst: map_reg(dst), src: map_reg8(src) },
            Instr::MovsxReg16Rm8 { dst, rm: crate::decoder::Rm8::Mem(ea) } => IrOp::MovsxReg16Rm8Mem { dst: map_reg(dst), ea: map_ea(ea) },
            Instr::MovsxReg16Rm16 { dst, rm: crate::decoder::Rm16::Reg(src) } => IrOp::MovsxReg16Rm16Reg { dst: map_reg(dst), src: map_reg(src) },
            Instr::MovsxReg16Rm16 { dst, rm: crate::decoder::Rm16::Mem(ea) } => IrOp::MovsxReg16Rm16Mem { dst: map_reg(dst), ea: map_ea(ea) },
            Instr::Les { dst, rm: crate::decoder::Rm16::Mem(ea) } => IrOp::Les { dst: map_reg(dst), ea: map_ea(ea) },
            Instr::Les { .. } => IrOp::Unsupported { name: "LES reg form" },
            Instr::Lds { dst, rm: crate::decoder::Rm16::Mem(ea) } => IrOp::Lds { dst: map_reg(dst), ea: map_ea(ea) },
            Instr::Lds { .. } => IrOp::Unsupported { name: "LDS reg form" },
            Instr::ImulRegRmImm8 { dst, rm: crate::decoder::Rm16::Reg(src), imm } => IrOp::ImulRegRegImm16 { dst: map_reg(dst), src: map_reg(src), imm: (*imm as i16) as u16 },
            Instr::ImulRegRmImm8 { dst, rm: crate::decoder::Rm16::Mem(ea), imm } => IrOp::ImulRegEaImm16 { dst: map_reg(dst), ea: map_ea(ea), imm: (*imm as i16) as u16 },
            Instr::ImulRegRmImm16 { dst, rm: crate::decoder::Rm16::Reg(src), imm } => IrOp::ImulRegRegImm16 { dst: map_reg(dst), src: map_reg(src), imm: *imm },
            Instr::ImulRegRmImm16 { dst, rm: crate::decoder::Rm16::Mem(ea), imm } => IrOp::ImulRegEaImm16 { dst: map_reg(dst), ea: map_ea(ea), imm: *imm },
            Instr::ImulRegRm16 { dst, rm: crate::decoder::Rm16::Reg(src) } => IrOp::ImulRegReg16 { dst: map_reg(dst), src: map_reg(src) },
            Instr::ImulRegRm16 { dst, rm: crate::decoder::Rm16::Mem(ea) } => IrOp::ImulRegEa16 { dst: map_reg(dst), ea: map_ea(ea) },
            Instr::Cbw => IrOp::Cbw,
            Instr::Cwd => IrOp::Cwd,
            Instr::XchgAxReg16 { reg } => IrOp::XchgReg16Reg16 { dst: Reg16::AX, src: map_reg(reg) },
            Instr::XchgRm16Reg16 { rm: crate::decoder::Rm16::Reg(dst), reg } => IrOp::XchgReg16Reg16 { dst: map_reg(dst), src: map_reg(reg) },
            Instr::XchgRm16Reg16 { rm: crate::decoder::Rm16::Mem(ea), reg } => IrOp::XchgEa16Reg16 { ea: map_ea(ea), reg: map_reg(reg) },
            Instr::Lahf => IrOp::Lahf,
            Instr::Sahf => IrOp::Sahf,
            Instr::Cmc => IrOp::Cmc,
            Instr::Xlat => IrOp::Xlat,
            Instr::Enter { .. } => IrOp::Unsupported { name: "ENTER" },
            Instr::Leave => IrOp::Leave,
            Instr::Pusha => IrOp::Pusha,
            Instr::Popa => IrOp::Popa,
            Instr::Wait => IrOp::Wait,
            Instr::Hlt => IrOp::Hlt,
            Instr::UnsupportedOp { name } => IrOp::Unsupported { name },
            Instr::CallRm16 { rm: crate::decoder::Rm16::Mem(ea) } => IrOp::CallEa16 { ea: map_ea(ea) },
            Instr::CallRm16 { rm: crate::decoder::Rm16::Reg(r) } => IrOp::CallReg16 { reg: map_reg(r) },
            Instr::JmpRm16 { rm: crate::decoder::Rm16::Mem(ea) } => IrOp::JmpEa16 { ea: map_ea(ea) },
            Instr::JmpRm16 { rm: crate::decoder::Rm16::Reg(r) } => IrOp::JmpReg16 { reg: map_reg(r) },
            Instr::UnaryRm16 { op, rm: crate::decoder::Rm16::Reg(reg) } => IrOp::UnaryReg16 { op:*op, reg: map_reg(reg) },
            Instr::UnaryRm16 { op, rm: crate::decoder::Rm16::Mem(ea) } => IrOp::UnaryEa16 { op:*op, ea: map_ea(ea) },
            Instr::UnaryRm8 { op, rm: crate::decoder::Rm8::Reg(reg) } => IrOp::UnaryReg8 { op:*op, reg: map_reg8(reg) },
            Instr::UnaryRm8 { op, rm: crate::decoder::Rm8::Mem(ea) } => IrOp::UnaryEa8 { op:*op, ea: map_ea(ea) },
            Instr::Pushf => IrOp::Pushf,
            Instr::Popf => IrOp::Popf,
            Instr::Bound { .. } => IrOp::Unsupported { name: "BOUND" },
            Instr::Aam { imm } => IrOp::Aam { imm:*imm },
            Instr::Aad { imm } => IrOp::Aad { imm:*imm },
            Instr::MovRm16Sreg { rm: crate::decoder::Rm16::Reg(reg), sreg } => IrOp::MovSregToReg16 { dst: map_reg(reg), sreg: *sreg },
            Instr::MovRm16Sreg { rm: crate::decoder::Rm16::Mem(ea), sreg } => IrOp::MovSregToEa16 { ea: map_ea(ea), sreg: *sreg },
            Instr::MovSregRm16 { sreg, rm: crate::decoder::Rm16::Reg(reg) } => IrOp::MovReg16ToSreg { sreg: *sreg, src: map_reg(reg) },
            Instr::MovSregRm16 { rm: crate::decoder::Rm16::Mem(ea), sreg } => IrOp::MovEa16ToSreg { sreg: *sreg, ea: map_ea(ea) },
            Instr::ShiftRm16Imm8 { rm: crate::decoder::Rm16::Reg(reg), op, count } => IrOp::ShiftReg16Imm8 { reg: map_reg(reg), op: *op, count: *count },
            Instr::ShiftRm16Imm8 { rm: crate::decoder::Rm16::Mem(ea), op, count } => IrOp::ShiftEa16Imm8 { ea: map_ea(ea), op: *op, count: *count },
            Instr::ShiftRm16Cl { rm: crate::decoder::Rm16::Reg(reg), op } => IrOp::ShiftReg16Cl { reg: map_reg(reg), op: *op },
            Instr::ShiftRm16Cl { rm: crate::decoder::Rm16::Mem(ea), op } => IrOp::ShiftEa16Cl { ea: map_ea(ea), op: *op },
            Instr::ShiftRm8Imm8 { rm: crate::decoder::Rm8::Reg(reg), op, count } => IrOp::ShiftReg8Imm8 { reg: map_reg8(reg), op:*op, count:*count },
            Instr::ShiftRm8Imm8 { rm: crate::decoder::Rm8::Mem(ea), op, count } => IrOp::ShiftEa8Imm8 { ea: map_ea(ea), op: *op, count: *count },
            Instr::ShiftRm8Cl { rm: crate::decoder::Rm8::Reg(reg), op } => IrOp::ShiftReg8Cl { reg: map_reg8(reg), op:*op },
            Instr::ShiftRm8Cl { rm: crate::decoder::Rm8::Mem(ea), op } => IrOp::ShiftEa8Cl { ea: map_ea(ea), op: *op },
            Instr::AluRm16Imm { rm: crate::decoder::Rm16::Reg(reg), op, imm, .. } => IrOp::AluReg16Imm { reg: map_reg(reg), op: *op, imm: *imm },
            Instr::AluRm16Imm { rm: crate::decoder::Rm16::Mem(ea), op, imm, signed_imm8: _ } => IrOp::AluEa16Imm { ea: map_ea(ea), op: *op, imm: *imm },
            Instr::AluRm8Imm { rm: crate::decoder::Rm8::Reg(reg), op, imm } => IrOp::AluReg8Imm { reg: map_reg8(reg), op: *op, imm: *imm },
            Instr::AluRm8Imm { rm: crate::decoder::Rm8::Mem(ea), op, imm } => IrOp::AluEa8Imm { ea: map_ea(ea), op: *op, imm: *imm },
            Instr::CallRel16 { target, return_ip, .. } => IrOp::CallRel16 { target_offset: *target, return_offset: *return_ip },
            Instr::RetNear => IrOp::RetNear,
            Instr::RetImm16 { imm } => IrOp::RetImm16 { imm: *imm },
            Instr::RetfImm16 { .. } => IrOp::Unsupported { name: "RETF imm16" },
            Instr::Cli => IrOp::Cli,
            Instr::Sti => IrOp::Sti,
            Instr::Clc => IrOp::Clc,
            Instr::Stc => IrOp::Stc,
        };
        instrs.push(IrInstr { source_offset: d.offset, source_len: d.len, op });
    }
    Ok(IrProgram { start_offset, instrs })
}
