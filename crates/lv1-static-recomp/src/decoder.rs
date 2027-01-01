use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum X86Reg16 { AX, CX, DX, BX, SP, BP, SI, DI }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum X86Reg8 { AL, CL, DL, BL, AH, CH, DH, BH }

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Instr {
    MovRegImm16 { reg: X86Reg16, imm: u16 },
    MovRegMemAbs16 { reg: X86Reg16, addr: u16 },
    MovMemAbsReg16 { addr: u16, reg: X86Reg16 },
    MovRegReg16 { dst: X86Reg16, src: X86Reg16 },
    MovReg8Reg8 { dst: X86Reg8, src: X86Reg8 },
    MovMemAbsImm16 { addr: u16, imm: u16 },
    MovMemAbsImm8 { addr: u16, imm: u8 },
    TestMemAbsImm16 { addr: u16, imm: u16 },
    TestAlImm8 { imm: u8 },
    TestReg8Imm8 { reg: X86Reg8, imm: u8 },
    TestReg8Reg8 { dst: X86Reg8, src: X86Reg8 },
    AndAlImm8 { imm: u8 },
    XorReg8Imm8 { reg: X86Reg8, imm: u8 },
    NotReg8 { reg: X86Reg8 },
    InAlDx,
    OutDxAl,
    OrRegMemAbs16 { reg: X86Reg16, addr: u16 },
    XorRegMemAbs16 { reg: X86Reg16, addr: u16 },
    AndRegMemAbs16 { reg: X86Reg16, addr: u16 },
    JzRel8 { disp: i8, target: u16 },
    JneRel8 { disp: i8, target: u16 },
    JcxzRel8 { disp: i8, target: u16 },
    LoopeRel8 { disp: i8, target: u16 },
    JmpRel8 { disp: i8, target: u16 },
    CmpAxImm16 { imm: u16 },
    CmpAlImm8 { imm: u8 },
    TestAxImm16 { imm: u16 },
    MovReg8Imm8 { reg: X86Reg8, imm: u8 },
    PushReg16 { reg: X86Reg16 },
    PopReg16 { reg: X86Reg16 },
    PushSeg { seg: u8 }, // 0=ES,1=CS,2=SS,3=DS
    PopSeg { seg: u8 },
    NotReg16 { reg: X86Reg16 },
    TestRm16Imm16 { rm: Rm16, imm: u16 },
    TestRm8Imm8 { rm: Rm8, imm: u8 },
    MovRm16Sreg { rm: Rm16, sreg: u8 },
    MovSregRm16 { sreg: u8, rm: Rm16 },
    ShiftRm16Imm8 { rm: Rm16, op: u8, count: u8 }, // op: 4=SHL,5=SHR,7=SAR,0=ROL,1=ROR,2=RCL,3=RCR
    ShiftRm16Cl { rm: Rm16, op: u8 },
    ShiftRm8Imm8 { rm: Rm8, op: u8, count: u8 },
    ShiftRm8Cl { rm: Rm8, op: u8 },

    AluRm16Imm { rm: Rm16, op: u8, imm: u16, signed_imm8: bool }, // op 0=ADD 1=OR 2=ADC 3=SBB 4=AND 5=SUB 6=XOR 7=CMP
    AluRm8Imm { rm: Rm8, op: u8, imm: u8 },
    MovR8Rm8 { dst: X86Reg8, rm: Rm8 },
    MovRm8R8 { rm: Rm8, src: X86Reg8 },
    MovR16Rm16 { dst: X86Reg16, rm: Rm16 },
    MovRm16R16 { rm: Rm16, src: X86Reg16 },
    MovRm8Imm8 { rm: Rm8, imm: u8 },
    MovRm16Imm16 { rm: Rm16, imm: u16 },
    MovAlMoffs16 { addr: u16 },
    MovMoffs16Al { addr: u16 },
    TestRm8Reg8 { ea: Ea16, src: X86Reg8 },
    TestRm16Reg16 { dst: X86Reg16, src: X86Reg16 },
    TestRm16Reg16Mem { ea: Ea16, src: X86Reg16 },
    NotRm8 { rm: Rm8 },
    UnaryRm8 { op: u8, rm: Rm8 },
    UnaryRm16 { op: u8, rm: Rm16 },
    NotRm16 { rm: Rm16 },
    IncRm16 { rm: Rm16 },
    DecRm16 { rm: Rm16 },
    IncRm8 { rm: Rm8 },
    DecRm8 { rm: Rm8 },
    PushRm16 { rm: Rm16 },
    AluRm16Reg16 { op: u8, rm: Rm16, reg: X86Reg16 },
    AluReg16Rm16 { op: u8, dst: X86Reg16, rm: Rm16 },
    AluRm8Reg8 { op: u8, rm: Rm8, reg: X86Reg8 },
    AluReg8Rm8 { op: u8, dst: X86Reg8, rm: Rm8 },
    AluAxImm16 { op: u8, imm: u16 },
    AluAlImm8 { op: u8, imm: u8 },
    IntImm8 { imm: u8 },
    CallFar { off: u16, seg: u16 },
    RetFar,
    Iret,
    Cld,
    Std,
    LeaReg16Ea { dst: X86Reg16, ea: Ea16 },
    SegOverride { seg: u8, inner: Box<Instr> }, // 26=ES,2E=CS,36=SS,3E=DS
    Nop,
    IncReg16 { reg: X86Reg16 },
    DecReg16 { reg: X86Reg16 },
    JmpRel16 { disp: i16, target: u16 },
    PushImm16 { imm: u16 },
    PushImm8 { imm: i8 },
    PopRm16 { rm: Rm16 },
    LoopneRel8 { disp: i8, target: u16 },
    LoopRel8 { disp: i8, target: u16 },
    InAlImm8 { imm: u8 },
    InAxImm8 { imm: u8 },
    InAxDx,
    OutImm8Al { imm: u8 },
    OutImm8Ax { imm: u8 },
    OutDxAx,
    XchgRm8Reg8 { rm: Rm8, reg: X86Reg8 },
    Pushf, Popf,
    Bound { reg: X86Reg16, rm: Rm16 },
    Aam { imm: u8 },
    Aad { imm: u8 },
    MovzxReg16Rm8 { dst: X86Reg16, rm: Rm8 },
    MovzxReg16Rm16 { dst: X86Reg16, rm: Rm16 },
    MovsxReg16Rm8 { dst: X86Reg16, rm: Rm8 },
    MovsxReg16Rm16 { dst: X86Reg16, rm: Rm16 },
    Les { dst: X86Reg16, rm: Rm16 },
    Lds { dst: X86Reg16, rm: Rm16 },
    UnsupportedOp { name: &'static str },
    ImulRegRmImm8 { dst: X86Reg16, rm: Rm16, imm: i8 },
    ImulRegRmImm16 { dst: X86Reg16, rm: Rm16, imm: u16 },
    ImulRegRm16 { dst: X86Reg16, rm: Rm16 },
    Cbw,
    Cwd,
    XchgAxReg16 { reg: X86Reg16 },
    XchgRm16Reg16 { rm: Rm16, reg: X86Reg16 },
    Lahf, Sahf, Cmc, Xlat,
    Leave,
    Enter { imm16: u16, imm8: u8 },
    Pusha, Popa, Wait, Hlt,
    CallRm16 { rm: Rm16 }, // FF /2
    JmpRm16 { rm: Rm16 },  // FF /4



    JccNear16 { cond: u8, disp: i16, target: u16 }, // 0F 80..8F
    Movsb, Movsw, Stosb, Stosw, Lodsb, Lodsw, Scasb, Scasw,
    RepStosb, RepStosw, RepMovsb, RepMovsw,
    Cmpsb, Cmpsw,










    CallRel16 { disp: i16, target: u16, return_ip: u16 },
    RetNear,
    RetImm16 { imm: u16 },
    RetfImm16 { imm: u16 },
    Cli,
    Sti,
    Clc,
    Stc,
}

fn reg16_from_code(code: u8) -> Option<X86Reg16> {
    match code & 7 {
        0 => Some(X86Reg16::AX),
        1 => Some(X86Reg16::CX),
        2 => Some(X86Reg16::DX),
        3 => Some(X86Reg16::BX),
        4 => Some(X86Reg16::SP),
        5 => Some(X86Reg16::BP),
        6 => Some(X86Reg16::SI),
        7 => Some(X86Reg16::DI),
        _ => None,
    }
}

fn reg8_from_code(code: u8) -> Option<X86Reg8> {
    match code & 7 {
        0=>Some(X86Reg8::AL),1=>Some(X86Reg8::CL),2=>Some(X86Reg8::DL),3=>Some(X86Reg8::BL),
        4=>Some(X86Reg8::AH),5=>Some(X86Reg8::CH),6=>Some(X86Reg8::DH),7=>Some(X86Reg8::BH),
        _=>None
    }
}

#[allow(dead_code)]
fn decode_ea16(bytes: &[u8], i: usize, modrm: u8) -> Result<(Ea16, usize), DecodeError> {
    let modb = (modrm >> 6) & 3;
    let rm = modrm & 7;
    let base = match rm { 0=>Ea16::BxSi,1=>Ea16::BxDi,2=>Ea16::BpSi,3=>Ea16::BpDi,4=>Ea16::Si,5=>Ea16::Di,6=>Ea16::Bp,7=>Ea16::Bx,_=>unreachable!() };
    match modb {
        0 => {
            if rm == 6 {
                if i+4 > bytes.len() { return Err(DecodeError{offset:i as u16, byte:bytes[i], reason:"truncated disp16 ea".into()}); }
                let disp = u16::from_le_bytes([bytes[i+2], bytes[i+3]]);
                Ok((Ea16::Disp16(disp), 4))
            } else {
                Ok((base, 2))
            }
        }
        1 => {
            if i+3 > bytes.len() { return Err(DecodeError{offset:i as u16, byte:bytes[i], reason:"truncated disp8 ea".into()}); }
            let disp = bytes[i+2] as i8 as i16;
            let ea = match rm { 0=>Ea16::BxSiDisp(disp),1=>Ea16::BxDiDisp(disp),2=>Ea16::BpSiDisp(disp),3=>Ea16::BpDiDisp(disp),4=>Ea16::SiDisp(disp),5=>Ea16::DiDisp(disp),6=>Ea16::BpDisp(disp),7=>Ea16::BxDisp(disp),_=>unreachable!() };
            Ok((ea, 3))
        }
        2 => {
            if i+4 > bytes.len() { return Err(DecodeError{offset:i as u16, byte:bytes[i], reason:"truncated disp16 ea".into()}); }
            let disp = i16::from_le_bytes([bytes[i+2], bytes[i+3]]);
            let ea = match rm { 0=>Ea16::BxSiDisp(disp),1=>Ea16::BxDiDisp(disp),2=>Ea16::BpSiDisp(disp),3=>Ea16::BpDiDisp(disp),4=>Ea16::SiDisp(disp),5=>Ea16::DiDisp(disp),6=>Ea16::BpDisp(disp),7=>Ea16::BxDisp(disp),_=>unreachable!() };
            Ok((ea, 4))
        }
        _ => Err(DecodeError{offset:i as u16, byte:bytes[i], reason:"modrm mod==3 not EA".into()}),
    }
}

#[allow(dead_code)]
fn decode_rm16(bytes: &[u8], i: usize, modrm: u8) -> Result<(Rm16, usize), DecodeError> {
    let modb = (modrm>>6)&3;
    let rm = reg16_from_code(modrm & 7).ok_or_else(|| DecodeError{offset:i as u16, byte:bytes[i], reason:"bad rm".into()})?;
    if modb == 3 { return Ok((Rm16::Reg(rm), 2)); }
    let (ea,len) = decode_ea16(bytes,i,modrm)?;
    Ok((Rm16::Mem(ea), len))
}

#[allow(dead_code)]
fn decode_rm8(bytes: &[u8], i: usize, modrm: u8) -> Result<(Rm8, usize), DecodeError> {
    let modb = (modrm>>6)&3;
    let rm = reg8_from_code(modrm & 7).ok_or_else(|| DecodeError{offset:i as u16, byte:bytes[i], reason:"bad rm".into()})?;
    if modb == 3 { return Ok((Rm8::Reg(rm), 2)); }
    let (ea,len) = decode_ea16(bytes,i,modrm)?;
    Ok((Rm8::Mem(ea), len))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ea16 {
    BxSi, BxDi, BpSi, BpDi, Si, Di, Disp16(u16), Bx, Bp,
    BxSiDisp(i16), BxDiDisp(i16), BpSiDisp(i16), BpDiDisp(i16), SiDisp(i16), DiDisp(i16), BpDisp(i16), BxDisp(i16),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rm16 { Reg(X86Reg16), Mem(Ea16) }

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rm8 { Reg(X86Reg8), Mem(Ea16) }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedInstr {
    pub offset: u16,
    pub len: u16,
    pub bytes: Vec<u8>,
    pub instr: Instr,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodeError {
    pub offset: u16,
    pub byte: u8,
    pub reason: String,
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "decode error at 0x{:04X} (byte 0x{:02X}): {}", self.offset, self.byte, self.reason)
    }
}
impl std::error::Error for DecodeError {}

fn decode_ea32_len(bytes: &[u8], i: usize, modrm: u8) -> Result<usize, DecodeError> {
    // returns total length from opcode byte at i (includes opcode+modrm+SIB+disp)
    // i points to opcode byte position; modrm is at i+1.
    let modb = (modrm >> 6) & 3;
    let rm = modrm & 7;
    if modb == 0b11 { return Ok(2); }
    let mut len: usize = 2; // opcode + modrm
    let has_sib = rm == 0b100;
    if has_sib {
        if i + 2 >= bytes.len() { return Err(DecodeError{offset:i as u16, byte:bytes[i], reason:"truncated SIB".into()}); }
        let sib = bytes[i+2];
        len += 1;
        let base = sib & 7;
        if modb == 0 && base == 0b101 { len += 4; }
    } else if modb == 0 && rm == 0b101 {
        len += 4; // disp32
    }
    match modb {
        0 => {}
        1 => { len += 1; }
        2 => { len += 4; }
        _ => {}
    }
    if i + len > bytes.len() { return Err(DecodeError{offset:i as u16, byte:bytes[i], reason:"truncated 32-bit EA".into()}); }
    Ok(len)
}

pub fn decode_one(bytes: &[u8], offset: u16) -> Result<DecodedInstr, DecodeError> {
    let i = offset as usize;
    if i >= bytes.len() {
        return Err(DecodeError { offset, byte: 0, reason: "out of bounds".into() });
    }
    let b0 = bytes[i];
    match b0 {
        0xB8..=0xBF => {
            if i + 3 > bytes.len() { return Err(DecodeError{offset, byte:b0, reason:"truncated MOV r16,imm16".into()}); }
            let reg = reg16_from_code(b0 - 0xB8).ok_or_else(|| DecodeError{offset, byte:b0, reason:"bad reg".into()})?;
            let imm = u16::from_le_bytes([bytes[i+1], bytes[i+2]]);
            Ok(DecodedInstr{offset, len:3, bytes: bytes[i..i+3].to_vec(), instr: Instr::MovRegImm16{reg, imm}})
        }
        0xA0 => {
            if i+3>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated MOV AL,moffs16".into()});}
            let addr=u16::from_le_bytes([bytes[i+1],bytes[i+2]]);
            Ok(DecodedInstr{offset,len:3,bytes:bytes[i..i+3].to_vec(),instr:Instr::MovAlMoffs16{addr}})
        }
        0xA1 => {
            if i + 3 > bytes.len() { return Err(DecodeError{offset, byte:b0, reason:"truncated MOV AX,[disp16]".into()}); }
            let addr = u16::from_le_bytes([bytes[i+1], bytes[i+2]]);
            Ok(DecodedInstr{offset, len:3, bytes: bytes[i..i+3].to_vec(), instr: Instr::MovRegMemAbs16{reg:X86Reg16::AX, addr}})
        }
        0xA2 => {
            if i+3>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated MOV moffs16,AL".into()});}
            let addr=u16::from_le_bytes([bytes[i+1],bytes[i+2]]);
            Ok(DecodedInstr{offset,len:3,bytes:bytes[i..i+3].to_vec(),instr:Instr::MovMoffs16Al{addr}})
        }
        0xA3 => {
            if i + 3 > bytes.len() { return Err(DecodeError{offset, byte:b0, reason:"truncated MOV [disp16],AX".into()}); }
            let addr = u16::from_le_bytes([bytes[i+1], bytes[i+2]]);
            Ok(DecodedInstr{offset, len:3, bytes: bytes[i..i+3].to_vec(), instr: Instr::MovMemAbsReg16{addr, reg:X86Reg16::AX}})
        }
        0x89 => {
            if i+2>bytes.len() { return Err(DecodeError{offset,byte:b0,reason:"truncated 89".into()}); }
            let modrm=bytes[i+1]; let src=reg16_from_code((modrm>>3)&7).ok_or_else(|| DecodeError{offset,byte:b0,reason:"bad reg".into()})?;
            let (rm,len)=decode_rm16(bytes,i,modrm)?;
            let instr = match &rm {
                Rm16::Reg(dst) => Instr::MovRegReg16{dst: dst.clone(), src},
                Rm16::Mem(Ea16::Disp16(addr)) => Instr::MovMemAbsReg16{addr:*addr, reg:src},
                _ => Instr::MovRm16R16{rm,src},
            };
            Ok(DecodedInstr{offset,len:len as u16, bytes:bytes[i..i+len].to_vec(), instr})
        }
        0x8B => {
            if i+2>bytes.len() { return Err(DecodeError{offset,byte:b0,reason:"truncated 8B".into()}); }
            let modrm=bytes[i+1]; let dst=reg16_from_code((modrm>>3)&7).ok_or_else(|| DecodeError{offset,byte:b0,reason:"bad reg".into()})?;
            let (rm,len)=decode_rm16(bytes,i,modrm)?;
            let instr = match &rm {
                Rm16::Reg(src) => Instr::MovRegReg16{dst, src: src.clone()},
                Rm16::Mem(Ea16::Disp16(addr)) => Instr::MovRegMemAbs16{reg:dst, addr:*addr},
                _ => Instr::MovR16Rm16{dst,rm},
            };
            Ok(DecodedInstr{offset,len:len as u16, bytes:bytes[i..i+len].to_vec(), instr})
        }
        0x01|0x09|0x11|0x19|0x21|0x29|0x31|0x39 => { // ALU r/m16, r16
            if i+2>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated ALU r/m16,r16".into()});}
            let modrm=bytes[i+1]; let reg=reg16_from_code((modrm>>3)&7).ok_or_else(|| DecodeError{offset,byte:b0,reason:"bad reg".into()})?;
            let (rm,len)=decode_rm16(bytes,i,modrm)?;
            let op = match b0 { 0x01=>0,0x09=>1,0x11=>2,0x19=>3,0x21=>4,0x29=>5,0x31=>6,0x39=>7,_=>0 };
            Ok(DecodedInstr{offset,len:len as u16, bytes:bytes[i..i+len].to_vec(), instr:Instr::AluRm16Reg16{op,rm,reg}})
        }
        0x03|0x0B|0x13|0x1B|0x23|0x2B|0x33|0x3B => { // ALU r16, r/m16
            if i+2>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated ALU r16,r/m16".into()});}
            let modrm=bytes[i+1]; let dst=reg16_from_code((modrm>>3)&7).ok_or_else(|| DecodeError{offset,byte:b0,reason:"bad reg".into()})?;
            let (rm,len)=decode_rm16(bytes,i,modrm)?;
            let op = match b0 { 0x03=>0,0x0B=>1,0x13=>2,0x1B=>3,0x23=>4,0x2B=>5,0x33=>6,0x3B=>7,_=>0 };
            // preserve legacy decode shapes used by existing tests
            let instr = match (&dst, &rm, b0) {
                (X86Reg16::AX, Rm16::Mem(Ea16::Disp16(addr)), 0x0B) => Instr::OrRegMemAbs16{reg:X86Reg16::AX, addr:*addr},
                (X86Reg16::AX, Rm16::Mem(Ea16::Disp16(addr)), 0x23) => Instr::AndRegMemAbs16{reg:X86Reg16::AX, addr:*addr},
                (X86Reg16::AX, Rm16::Mem(Ea16::Disp16(addr)), 0x33) => Instr::XorRegMemAbs16{reg:X86Reg16::AX, addr:*addr},
                _ => Instr::AluReg16Rm16{op,dst,rm},
            };
            Ok(DecodedInstr{offset,len:len as u16, bytes:bytes[i..i+len].to_vec(), instr})
        }
        0x05|0x0D|0x15|0x1D|0x25|0x2D|0x35 => {
            if i+3>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated ALU AX,imm16".into()});}
            let imm=u16::from_le_bytes([bytes[i+1],bytes[i+2]]);
            let op = match b0 { 0x05=>0,0x0D=>1,0x15=>2,0x1D=>3,0x25=>4,0x2D=>5,0x35=>6,_=>0 };
            Ok(DecodedInstr{offset,len:3,bytes:bytes[i..i+3].to_vec(),instr:Instr::AluAxImm16{op,imm}})
        }
        0x00|0x08|0x10|0x18|0x20|0x28|0x30|0x38 => { // ALU r/m8,r8
            if i+2>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated ALU r/m8,r8".into()});}
            let modrm=bytes[i+1]; let reg=reg8_from_code((modrm>>3)&7).ok_or_else(|| DecodeError{offset,byte:b0,reason:"bad reg".into()})?;
            let (rm,len)=decode_rm8(bytes,i,modrm)?;
            let op = match b0 { 0x00=>0,0x08=>1,0x10=>2,0x18=>3,0x20=>4,0x28=>5,0x30=>6,0x38=>7,_=>0 };
            Ok(DecodedInstr{offset,len:len as u16, bytes:bytes[i..i+len].to_vec(), instr:Instr::AluRm8Reg8{op,rm,reg}})
        }
        0x02|0x0A|0x12|0x1A|0x22|0x2A|0x32|0x3A => { // ALU r8,r/m8
            if i+2>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated ALU r8,r/m8".into()});}
            let modrm=bytes[i+1]; let dst=reg8_from_code((modrm>>3)&7).ok_or_else(|| DecodeError{offset,byte:b0,reason:"bad reg".into()})?;
            let (rm,len)=decode_rm8(bytes,i,modrm)?;
            let op = match b0 { 0x02=>0,0x0A=>1,0x12=>2,0x1A=>3,0x22=>4,0x2A=>5,0x32=>6,0x3A=>7,_=>0 };
            Ok(DecodedInstr{offset,len:len as u16, bytes:bytes[i..i+len].to_vec(), instr:Instr::AluReg8Rm8{op,dst,rm}})
        }
        0x04|0x0C|0x14|0x1C|0x2C|0x34 => { // ALU AL,imm8
            if i+2>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated ALU AL,imm8".into()});}
            let imm=bytes[i+1]; let op = match b0 { 0x04=>0,0x0C=>1,0x14=>2,0x1C=>3,0x2C=>5,0x34=>6,_=>0 };
            // preserve legacy for 0x24? 0x24 is AND AL,imm8 handled earlier; not here.
            Ok(DecodedInstr{offset,len:2,bytes:bytes[i..i+2].to_vec(),instr:Instr::AluAlImm8{op,imm}})
        }
        0xC6 => {
            if i + 2 > bytes.len() { return Err(DecodeError{offset, byte:b0, reason:"truncated C6".into()}); }
            let modrm = bytes[i+1];
            let op = (modrm >> 3) & 7;
            if op != 0 { return Err(DecodeError{offset,byte:b0,reason:format!("unsupported C6 /{op}")}); }
            let (rm,len)=decode_rm8(bytes,i,modrm)?;
            if i+len+1>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated C6 imm8".into()});}
            let imm=bytes[i+len];
            let instr = match &rm { Rm8::Mem(Ea16::Disp16(addr)) => Instr::MovMemAbsImm8{addr:*addr, imm}, _ => Instr::MovRm8Imm8{rm, imm} };
            Ok(DecodedInstr{offset, len:(len+1) as u16, bytes: bytes[i..i+len+1].to_vec(), instr})
        }
        0xC7 => {
            if i + 2 > bytes.len() { return Err(DecodeError{offset, byte:b0, reason:"truncated C7".into()}); }
            let modrm = bytes[i+1];
            let op = (modrm >> 3) & 7;
            if op != 0 { return Err(DecodeError{offset,byte:b0,reason:format!("unsupported C7 /{op}")}); }
            let (rm,len)=decode_rm16(bytes,i,modrm)?;
            if i+len+2>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated C7 imm16".into()});}
            let imm=u16::from_le_bytes([bytes[i+len],bytes[i+len+1]]);
            let instr = match &rm { Rm16::Mem(Ea16::Disp16(addr)) => Instr::MovMemAbsImm16{addr:*addr, imm}, _ => Instr::MovRm16Imm16{rm, imm} };
            Ok(DecodedInstr{offset, len:(len+2) as u16, bytes: bytes[i..i+len+2].to_vec(), instr})
        }
        0xF7 => {
            if i + 2 > bytes.len() { return Err(DecodeError{offset, byte:b0, reason:"truncated F7".into()}); }
            let modrm = bytes[i+1];
            let modb = (modrm>>6)&3; let op=(modrm>>3)&7; let rm_code = modrm & 7;
            if modb == 0b11 {
                let reg = reg16_from_code(rm_code).ok_or_else(|| DecodeError{offset,byte:b0,reason:"bad reg".into()})?;
                return match op {
                    0 => { if i+4>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated TEST r16,imm16".into()});} let imm=u16::from_le_bytes([bytes[i+2],bytes[i+3]]); Ok(DecodedInstr{offset,len:4,bytes:bytes[i..i+4].to_vec(),instr:Instr::TestRm16Imm16{rm:Rm16::Reg(reg),imm}}) }
                    2 => Ok(DecodedInstr{offset,len:2,bytes:bytes[i..i+2].to_vec(),instr:Instr::NotReg16{reg}}),
                    3|4|5|6|7 => Ok(DecodedInstr{offset,len:2,bytes:bytes[i..i+2].to_vec(),instr:Instr::UnaryRm16{op,rm:Rm16::Reg(reg)}}),
                    _ => Err(DecodeError{offset,byte:b0,reason:format!("unsupported F7 /{op} reg")})
                };
            }
            let (rm,len)=decode_rm16(bytes,i,modrm)?;
            match op {
                0 => {
                    if i+len+2>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated TEST r/m16,imm16".into()});}
                    let imm=u16::from_le_bytes([bytes[i+len],bytes[i+len+1]]);
                    let instr = match &rm { Rm16::Mem(Ea16::Disp16(addr)) => Instr::TestMemAbsImm16{addr:*addr,imm}, _ => Instr::TestRm16Imm16{rm,imm} };
                    Ok(DecodedInstr{offset,len:(len+2) as u16,bytes:bytes[i..i+len+2].to_vec(),instr})
                }
                2 => {
                    let instr = match &rm { Rm16::Reg(reg)=>Instr::NotReg16{reg:reg.clone()}, _=>Instr::NotRm16{rm} };
                    Ok(DecodedInstr{offset,len:len as u16,bytes:bytes[i..i+len].to_vec(),instr})
                }
                3|4|5|6|7 => Ok(DecodedInstr{offset,len:len as u16,bytes:bytes[i..i+len].to_vec(),instr:Instr::UnaryRm16{op,rm}}),
                _ => Err(DecodeError{offset,byte:b0,reason:format!("unsupported F7 /{op} modrm 0x{modrm:02X}")}),
            }
        }
                0x74 => {
            if i + 2 > bytes.len() { return Err(DecodeError{offset, byte:b0, reason:"truncated JZ".into()}); }
            let disp = bytes[i+1] as i8;
            let next = offset.wrapping_add(2);
            let target = (next as i32 + disp as i32) as u16;
            Ok(DecodedInstr{offset, len:2, bytes: bytes[i..i+2].to_vec(), instr: Instr::JzRel8{disp, target}})
        }
        0x75 => {
            if i + 2 > bytes.len() { return Err(DecodeError{offset, byte:b0, reason:"truncated JNE".into()}); }
            let disp = bytes[i+1] as i8;
            let next = offset.wrapping_add(2);
            let target = (next as i32 + disp as i32) as u16;
            Ok(DecodedInstr{offset, len:2, bytes: bytes[i..i+2].to_vec(), instr: Instr::JneRel8{disp, target}})
        }
        0xE3 => {
            if i + 2 > bytes.len() { return Err(DecodeError{offset, byte:b0, reason:"truncated JCXZ".into()}); }
            let disp = bytes[i+1] as i8;
            let next = offset.wrapping_add(2);
            let target = (next as i32 + disp as i32) as u16;
            Ok(DecodedInstr{offset, len:2, bytes: bytes[i..i+2].to_vec(), instr: Instr::JcxzRel8{disp, target}})
        }
        0xE1 => {
            if i + 2 > bytes.len() { return Err(DecodeError{offset, byte:b0, reason:"truncated LOOPE".into()}); }
            let disp = bytes[i+1] as i8;
            let next = offset.wrapping_add(2);
            let target = (next as i32 + disp as i32) as u16;
            Ok(DecodedInstr{offset, len:2, bytes: bytes[i..i+2].to_vec(), instr: Instr::LoopeRel8{disp, target}})
        }
0xE8 => {
            if i + 3 > bytes.len() { return Err(DecodeError{offset, byte:b0, reason:"truncated CALL".into()}); }
            let disp = i16::from_le_bytes([bytes[i+1], bytes[i+2]]);
            let next = offset.wrapping_add(3);
            let target = (next as i32 + disp as i32) as u16;
            Ok(DecodedInstr{offset, len:3, bytes: bytes[i..i+3].to_vec(), instr: Instr::CallRel16{disp, target, return_ip: next}})
        }
        0xEC => Ok(DecodedInstr{offset, len:1, bytes: bytes[i..i+1].to_vec(), instr: Instr::InAlDx}),
        0xED => Ok(DecodedInstr{offset, len:1, bytes: bytes[i..i+1].to_vec(), instr: Instr::InAxDx}),
        0xEE => Ok(DecodedInstr{offset, len:1, bytes: bytes[i..i+1].to_vec(), instr: Instr::OutDxAl}),
        0xEF => Ok(DecodedInstr{offset, len:1, bytes: bytes[i..i+1].to_vec(), instr: Instr::OutDxAx}),
        0xA8 => {
            if i+2>bytes.len() { return Err(DecodeError{offset, byte:b0, reason:"truncated TEST AL,imm8".into()}); }
            Ok(DecodedInstr{offset, len:2, bytes: bytes[i..i+2].to_vec(), instr: Instr::TestAlImm8{imm: bytes[i+1]}})
        }
        0x24 => {
            if i+2>bytes.len() { return Err(DecodeError{offset, byte:b0, reason:"truncated AND AL,imm8".into()}); }
            Ok(DecodedInstr{offset, len:2, bytes: bytes[i..i+2].to_vec(), instr: Instr::AndAlImm8{imm: bytes[i+1]}})
        }
        0x3C => {
            if i+2>bytes.len() { return Err(DecodeError{offset, byte:b0, reason:"truncated CMP AL,imm8".into()}); }
            Ok(DecodedInstr{offset, len:2, bytes: bytes[i..i+2].to_vec(), instr: Instr::CmpAlImm8{imm: bytes[i+1]}})
        }
        0x3D => {
            if i+3>bytes.len() { return Err(DecodeError{offset, byte:b0, reason:"truncated CMP AX,imm16".into()}); }
            let imm=u16::from_le_bytes([bytes[i+1], bytes[i+2]]);
            Ok(DecodedInstr{offset, len:3, bytes: bytes[i..i+3].to_vec(), instr: Instr::CmpAxImm16{imm}})
        }
        0xA9 => {
            if i+3>bytes.len() { return Err(DecodeError{offset, byte:b0, reason:"truncated TEST AX,imm16".into()}); }
            let imm=u16::from_le_bytes([bytes[i+1], bytes[i+2]]);
            Ok(DecodedInstr{offset, len:3, bytes: bytes[i..i+3].to_vec(), instr: Instr::TestAxImm16{imm}})
        }
        0xEB => {
            if i + 2 > bytes.len() { return Err(DecodeError{offset, byte:b0, reason:"truncated JMP rel8".into()}); }
            let disp = bytes[i+1] as i8;
            let next = offset.wrapping_add(2);
            let target = (next as i32 + disp as i32) as u16;
            Ok(DecodedInstr{offset, len:2, bytes: bytes[i..i+2].to_vec(), instr: Instr::JmpRel8{disp, target}})
        }
        0xB0..=0xB7 => {
            if i+2>bytes.len() { return Err(DecodeError{offset, byte:b0, reason:"truncated MOV r8,imm8".into()}); }
            let reg = reg8_from_code(b0 - 0xB0).ok_or_else(|| DecodeError{offset, byte:b0, reason:"bad reg".into()})?;
            Ok(DecodedInstr{offset, len:2, bytes: bytes[i..i+2].to_vec(), instr: Instr::MovReg8Imm8{reg, imm: bytes[i+1]}})
        }
        0x67 => {
            // Address-size override (32-bit EA in 16-bit mode): decode length, fail-closed semantics.
            if i+2>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated 67 prefix".into()});}
            let b1 = bytes[i+1];
            let (len, name): (u16, &'static str) = match b1 {
                0x0F => {
                    if i+3>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated 67 0F".into()});}
                    let b2 = bytes[i+2];
                    let len: u16 = match b2 {
                        0x80..=0x8F => 6,
                        _ => {
                            if i+4>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated 67 0F modrm".into()});}
                            let modrm = bytes[i+3];
                            let l = decode_ea32_len(bytes, i+2, modrm)?;
                            (1 + l) as u16
                        }
                    };
                    return Ok(DecodedInstr{offset,len,bytes:bytes[i..i+len as usize].to_vec(),instr:Instr::UnsupportedOp{name:"67 0F 32-bit addr op"}});
                }
                0xA4|0xA5|0xA6|0xA7|0xAA|0xAB|0xAC|0xAD|0xAE|0xAF|0x90 => (2, "67 string/nop"),
                0xE3 => (3, "67 JCXZ"),
                0x00..=0x3F | 0x62 | 0x69 | 0x6B | 0x80..=0x8F | 0xC0|0xC1|0xC4|0xC5|0xC6|0xC7|0xD0..=0xD3|0xF6|0xF7|0xFE|0xFF => {
                    if i+3>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated 67 modrm".into()});}
                    let modrm = bytes[i+2];
                    let l = decode_ea32_len(bytes, i+1, modrm)?;
                    let mut len = (1 + l) as u16;
                    let extra: usize = match b1 {
                        0x80|0x83|0xC0|0xC1|0xC6|0x6B => 1,
                        0x81|0x69|0xC7 => 2,
                        0xF6 => { let op=(modrm>>3)&7; if op==0 {1} else {0} }
                        0xF7 => { let op=(modrm>>3)&7; if op==0 {2} else {0} }
                        _ => 0,
                    };
                    len += extra as u16;
                    (len, "67 modrm op")
                }
                _ => return Err(DecodeError{offset,byte:b0,reason:format!("unsupported address-size prefix 0x67 {:02X}", b1)}),
            };
            return Ok(DecodedInstr{offset,len,bytes:bytes[i..i+len as usize].to_vec(),instr:Instr::UnsupportedOp{name}});
        }
        0x66 => {
            // 32-bit operand-size prefix: decode length for discovery, fail-closed semantics.
            if i+2>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated 66 prefix".into()});}
            let b1 = bytes[i+1];
            let (len, name): (u16, &'static str) = match b1 {
                0xA5 => (2, "MOVSD"), 0xA7 => (2, "CMPSD"), 0xAB => (2, "STOSD"), 0xAF => (2, "SCASD"), 0xA3 => (6, "MOV moffs32,EAX"), 0xA1 => (6, "MOV EAX,moffs32"),
                0x40..=0x4F => (2, "INC/DEC r32"), 0x50..=0x57 => (2, "PUSH r32"), 0x58..=0x5F => (2, "POP r32"),
                0x90 => (2, "NOP(66)"), 0x98 => (2, "CWDE"), 0x99 => (2, "CDQ"),
                0xB8..=0xBF => (6, "MOV r32,imm32"),
                0xC7 => { let modrm=bytes[i+2]; let (_rm,l)=decode_rm16(bytes,i+1,modrm)?; ((1+l+4) as u16, "MOV r/m32,imm32") }
                0x81 => { let modrm=bytes[i+2]; let (_rm,l)=decode_rm16(bytes,i+1,modrm)?; ((1+l+4) as u16, "ALU r/m32,imm32") }
                0x83 => { let modrm=bytes[i+2]; let (_rm,l)=decode_rm16(bytes,i+1,modrm)?; ((1+l+1) as u16, "ALU r/m32,imm8") }
                0xF7 => {
                    if i+3>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated 66 F7".into()});}
                    let modrm=bytes[i+2]; let op=(modrm>>3)&7; let (_rm,l)=decode_rm16(bytes,i+1,modrm)?; 
                    let extra = if op==0 { 4 } else { 0 };
                    ((1+l+extra) as u16, "F7 32-bit")
                }
                0x8B|0x89|0x01|0x03|0x09|0x0B|0x11|0x13|0x19|0x1B|0x21|0x23|0x25|0x29|0x2B|0x31|0x33|0x39|0x3B|0x85|0x87|0x8D|0x8F|0xC1|0xD1|0xD3|0xFF => {
                    if i+3>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated 66 modrm".into()});}
                    let modrm=bytes[i+2]; let (_rm,l)=decode_rm16(bytes,i+1,modrm)?; ((1+l) as u16, "32-bit modrm op")
                }
                0x0F => {
                    // 66 0F xx ... (32-bit extended). Decode length best-effort by reusing 0F decoder on the inner bytes? 
                    // Fallback: fail-closed as unsupported instruction (not decode failure) by parsing common modrm forms.
                    if i+3>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated 66 0F".into()});}
                    let b2 = bytes[i+2];
                    // Most 0F xx forms are modrm; some are Jcc near (80..8F) with rel16.
                    let len: u16 = match b2 {
                        0x80..=0x8F => 6, // 66 0F 8x disp16
                        0xA4 | 0xAC => { let modrm=bytes[i+3]; let (_rm,l)=decode_rm16(bytes,i+2,modrm)?; (2+l+1) as u16 } // shld imm8
                        0xA5 | 0xAD => { let modrm=bytes[i+3]; let (_rm,l)=decode_rm16(bytes,i+2,modrm)?; (2+l) as u16 }
                        _ => { let modrm=bytes[i+3]; let (_rm,l)=decode_rm16(bytes,i+2,modrm)?; (2+l) as u16 }
                    };
                    return Ok(DecodedInstr{offset,len,bytes:bytes[i..i+len as usize].to_vec(),instr:Instr::UnsupportedOp{name:"66 0F 32-bit op"}});
                }
                _ => return Err(DecodeError{offset,byte:b0,reason:format!("unsupported operand-size prefix 0x66 {:02X}", b1)}),
            };
            return Ok(DecodedInstr{offset,len,bytes:bytes[i..i+len as usize].to_vec(),instr:Instr::UnsupportedOp{name}});
        }
        0x26 | 0x2E | 0x36 | 0x3E | 0x64 | 0x65 => {
            // segment override prefix - decode inner instruction
            if i+1 >= bytes.len() { return Err(DecodeError{offset,byte:b0,reason:"truncated segment override".into()}); }
            let inner = decode_one(bytes, (offset as usize + 1) as u16)?;
            let mut b = vec![b0];
            b.extend_from_slice(&inner.bytes);
            return Ok(DecodedInstr{offset, len: 1 + inner.len, bytes: b, instr: Instr::SegOverride{seg:b0, inner: Box::new(inner.instr)}});
        }
        0x68 => { if i+3>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated PUSH imm16".into()});} let imm=u16::from_le_bytes([bytes[i+1],bytes[i+2]]); Ok(DecodedInstr{offset,len:3,bytes:bytes[i..i+3].to_vec(),instr:Instr::PushImm16{imm}}) }
        0x69 => {
            if i+2>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated IMUL imm16".into()});}
            let modrm=bytes[i+1]; let dst=reg16_from_code((modrm>>3)&7).ok_or_else(|| DecodeError{offset,byte:b0,reason:"bad reg".into()})?;
            let (rm,len)=decode_rm16(bytes,i,modrm)?;
            if i+len+2>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated IMUL imm16 imm".into()});}
            let imm=u16::from_le_bytes([bytes[i+len],bytes[i+len+1]]);
            Ok(DecodedInstr{offset,len:(len+2) as u16,bytes:bytes[i..i+len+2].to_vec(),instr:Instr::ImulRegRmImm16{dst,rm,imm}})
        }
        0x6B => {
            if i+2>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated IMUL imm8".into()});}
            let modrm=bytes[i+1]; let dst=reg16_from_code((modrm>>3)&7).ok_or_else(|| DecodeError{offset,byte:b0,reason:"bad reg".into()})?;
            let (rm,len)=decode_rm16(bytes,i,modrm)?;
            if i+len+1>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated IMUL imm8 imm".into()});}
            let imm=bytes[i+len] as i8;
            Ok(DecodedInstr{offset,len:(len+1) as u16,bytes:bytes[i..i+len+1].to_vec(),instr:Instr::ImulRegRmImm8{dst,rm,imm}})
        }
        0x6A => { if i+2>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated PUSH imm8".into()});} Ok(DecodedInstr{offset,len:2,bytes:bytes[i..i+2].to_vec(),instr:Instr::PushImm8{imm:bytes[i+1] as i8}}) }
        0x6C => Ok(DecodedInstr{offset,len:1,bytes:bytes[i..i+1].to_vec(),instr:Instr::UnsupportedOp{name:"INSB"}}),
        0x6D => Ok(DecodedInstr{offset,len:1,bytes:bytes[i..i+1].to_vec(),instr:Instr::UnsupportedOp{name:"INSW"}}),
        0x6E => Ok(DecodedInstr{offset,len:1,bytes:bytes[i..i+1].to_vec(),instr:Instr::UnsupportedOp{name:"OUTSB"}}),
        0x6F => Ok(DecodedInstr{offset,len:1,bytes:bytes[i..i+1].to_vec(),instr:Instr::UnsupportedOp{name:"OUTSW"}}),
        0x8F => { if i+2>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated POP r/m16".into()});} let modrm=bytes[i+1]; let op=(modrm>>3)&7; if op!=0 { return Err(DecodeError{offset,byte:b0,reason:format!("unsupported 8F /{op}")}); } let (rm,len)=decode_rm16(bytes,i,modrm)?; Ok(DecodedInstr{offset,len:len as u16,bytes:bytes[i..i+len].to_vec(),instr:Instr::PopRm16{rm}}) }
        0x98 => Ok(DecodedInstr{offset,len:1,bytes:bytes[i..i+1].to_vec(),instr:Instr::Cbw}),
        0x99 => Ok(DecodedInstr{offset,len:1,bytes:bytes[i..i+1].to_vec(),instr:Instr::Cwd}),
        0x90 => Ok(DecodedInstr{offset,len:1,bytes:bytes[i..i+1].to_vec(),instr:Instr::Nop}),
        0x9B => Ok(DecodedInstr{offset,len:1,bytes:bytes[i..i+1].to_vec(),instr:Instr::Wait}),
        0x91..=0x97 => {
            let reg = reg16_from_code(b0-0x90).ok_or_else(|| DecodeError{offset,byte:b0,reason:"bad reg".into()})?;
            Ok(DecodedInstr{offset,len:1,bytes:bytes[i..i+1].to_vec(),instr:Instr::XchgAxReg16{reg}})
        }
        0x40..=0x47 => { let reg = reg16_from_code(b0-0x40).ok_or_else(|| DecodeError{offset,byte:b0,reason:"bad reg".into()})?; Ok(DecodedInstr{offset,len:1,bytes:bytes[i..i+1].to_vec(),instr:Instr::IncReg16{reg}}) }
        0x48..=0x4F => { let reg = reg16_from_code(b0-0x48).ok_or_else(|| DecodeError{offset,byte:b0,reason:"bad reg".into()})?; Ok(DecodedInstr{offset,len:1,bytes:bytes[i..i+1].to_vec(),instr:Instr::DecReg16{reg}}) }
        0x70..=0x7F => {
            if i+2>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated Jcc short".into()});}
            let disp=bytes[i+1] as i8;
            let next=offset.wrapping_add(2);
            let target=(next as i32 + disp as i32) as u16;
            Ok(DecodedInstr{offset,len:2,bytes:bytes[i..i+2].to_vec(),instr:Instr::JccNear16{cond:b0-0x70, disp: disp as i16, target}})
        }
        0xE0 => {
            if i+2>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated LOOPNE".into()});}
            let disp=bytes[i+1] as i8; let next=offset.wrapping_add(2); let target=(next as i32 + disp as i32) as u16;
            Ok(DecodedInstr{offset,len:2,bytes:bytes[i..i+2].to_vec(),instr:Instr::LoopneRel8{disp,target}})
        }
        0xE2 => {
            if i+2>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated LOOP".into()});}
            let disp=bytes[i+1] as i8; let next=offset.wrapping_add(2); let target=(next as i32 + disp as i32) as u16;
            Ok(DecodedInstr{offset,len:2,bytes:bytes[i..i+2].to_vec(),instr:Instr::LoopRel8{disp,target}})
        }
        0xE4 => { if i+2>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated IN AL,imm8".into()});} Ok(DecodedInstr{offset,len:2,bytes:bytes[i..i+2].to_vec(),instr:Instr::InAlImm8{imm:bytes[i+1]}}) }
        0xE5 => { if i+2>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated IN AX,imm8".into()});} Ok(DecodedInstr{offset,len:2,bytes:bytes[i..i+2].to_vec(),instr:Instr::InAxImm8{imm:bytes[i+1]}}) }
        0xE6 => { if i+2>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated OUT imm8,AL".into()});} Ok(DecodedInstr{offset,len:2,bytes:bytes[i..i+2].to_vec(),instr:Instr::OutImm8Al{imm:bytes[i+1]}}) }
        0xE7 => { if i+2>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated OUT imm8,AX".into()});} Ok(DecodedInstr{offset,len:2,bytes:bytes[i..i+2].to_vec(),instr:Instr::OutImm8Ax{imm:bytes[i+1]}}) }
        0xE9 => {
            if i+3>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated JMP rel16".into()});}
            let disp=i16::from_le_bytes([bytes[i+1],bytes[i+2]]);
            let next=offset.wrapping_add(3);
            let target=(next as i32 + disp as i32) as u16;
            Ok(DecodedInstr{offset,len:3,bytes:bytes[i..i+3].to_vec(),instr:Instr::JmpRel16{disp,target}})
        }
        0x06 => Ok(DecodedInstr{offset,len:1,bytes:bytes[i..i+1].to_vec(),instr:Instr::PushSeg{seg:0}}),
        0x0E => Ok(DecodedInstr{offset,len:1,bytes:bytes[i..i+1].to_vec(),instr:Instr::PushSeg{seg:1}}),
        0x16 => Ok(DecodedInstr{offset,len:1,bytes:bytes[i..i+1].to_vec(),instr:Instr::PushSeg{seg:2}}),
        0x1E => Ok(DecodedInstr{offset,len:1,bytes:bytes[i..i+1].to_vec(),instr:Instr::PushSeg{seg:3}}),
        0x07 => Ok(DecodedInstr{offset,len:1,bytes:bytes[i..i+1].to_vec(),instr:Instr::PopSeg{seg:0}}),
        0x17 => Ok(DecodedInstr{offset,len:1,bytes:bytes[i..i+1].to_vec(),instr:Instr::PopSeg{seg:2}}),
        0x1F => Ok(DecodedInstr{offset,len:1,bytes:bytes[i..i+1].to_vec(),instr:Instr::PopSeg{seg:3}}),
        0x50..=0x57 => {
            let reg = reg16_from_code(b0-0x50).ok_or_else(|| DecodeError{offset,byte:b0,reason:"bad reg".into()})?;
            Ok(DecodedInstr{offset,len:1,bytes:bytes[i..i+1].to_vec(),instr:Instr::PushReg16{reg}})
        }
        0x58..=0x5F => {
            let reg = reg16_from_code(b0-0x58).ok_or_else(|| DecodeError{offset,byte:b0,reason:"bad reg".into()})?;
            Ok(DecodedInstr{offset,len:1,bytes:bytes[i..i+1].to_vec(),instr:Instr::PopReg16{reg}})
        }
        0xFE => {
            if i+2>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated FE".into()});}
            let modrm=bytes[i+1]; let op=(modrm>>3)&7; let (rm,len)=decode_rm8(bytes,i,modrm)?;
            let instr = match op { 0=>Instr::IncRm8{rm}, 1=>Instr::DecRm8{rm}, _=>return Err(DecodeError{offset,byte:b0,reason:format!("unsupported FE /{op}")}) };
            Ok(DecodedInstr{offset,len:len as u16, bytes:bytes[i..i+len].to_vec(), instr})
        }
        0xFF => {
            if i+2>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated FF".into()});}
            let modrm=bytes[i+1]; let op=(modrm>>3)&7; let (rm,len)=decode_rm16(bytes,i,modrm)?;
            let instr = match op {
                0=>Instr::IncRm16{rm},
                1=>Instr::DecRm16{rm},
                2=>Instr::CallRm16{rm},
                4=>Instr::JmpRm16{rm},
                6=>Instr::PushRm16{rm},
                3|5=>return Err(DecodeError{offset,byte:b0,reason:format!("unsupported FF /{op} indirect far call/jmp (fail-closed)")}),
                _=>return Err(DecodeError{offset,byte:b0,reason:format!("unsupported FF /{op}")}),
            };
            Ok(DecodedInstr{offset,len:len as u16, bytes:bytes[i..i+len].to_vec(), instr})
        }
        0x8C => {
            if i+2>bytes.len() { return Err(DecodeError{offset,byte:b0,reason:"truncated 8C".into()}); }
            let modrm=bytes[i+1]; let sreg=(modrm>>3)&7; let (rm,len)=decode_rm16(bytes,i,modrm)?;
            Ok(DecodedInstr{offset,len:len as u16, bytes:bytes[i..i+len].to_vec(), instr:Instr::MovRm16Sreg{rm,sreg}})
        }
        0x8D => {
            if i+2>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated LEA".into()});}
            let modrm=bytes[i+1]; let dst=reg16_from_code((modrm>>3)&7).ok_or_else(|| DecodeError{offset,byte:b0,reason:"bad reg".into()})?;
            let modb=(modrm>>6)&3; if modb==0b11 { return Err(DecodeError{offset,byte:b0,reason:"LEA requires memory operand".into()}); }
            let (rm,len)=decode_rm16(bytes,i,modrm)?;
            match rm { Rm16::Mem(ea)=>Ok(DecodedInstr{offset,len:len as u16,bytes:bytes[i..i+len].to_vec(),instr:Instr::LeaReg16Ea{dst,ea}}), _=>Err(DecodeError{offset,byte:b0,reason:"LEA bad rm".into()}) }
        }
        0x8E => {
            if i+2>bytes.len() { return Err(DecodeError{offset,byte:b0,reason:"truncated 8E".into()}); }
            let modrm=bytes[i+1]; let sreg=(modrm>>3)&7; let (rm,len)=decode_rm16(bytes,i,modrm)?;
            Ok(DecodedInstr{offset,len:len as u16, bytes:bytes[i..i+len].to_vec(), instr:Instr::MovSregRm16{sreg,rm}})
        }
        0xC1 => {
            if i+3>bytes.len() { return Err(DecodeError{offset,byte:b0,reason:"truncated C1".into()}); }
            let modrm=bytes[i+1]; let op=(modrm>>3)&7; let (rm,len)=decode_rm16(bytes,i,modrm)?;
            let imm=bytes[i+len];
            Ok(DecodedInstr{offset,len:(len+1) as u16, bytes:bytes[i..i+len+1].to_vec(), instr:Instr::ShiftRm16Imm8{rm,op,count:imm}})
        }
        0xD1 => {
            if i+2>bytes.len() { return Err(DecodeError{offset,byte:b0,reason:"truncated D1".into()}); }
            let modrm=bytes[i+1]; let op=(modrm>>3)&7; let (rm,len)=decode_rm16(bytes,i,modrm)?;
            Ok(DecodedInstr{offset,len:len as u16, bytes:bytes[i..i+len].to_vec(), instr:Instr::ShiftRm16Imm8{rm,op,count:1}})
        }
        0xD3 => {
            if i+2>bytes.len() { return Err(DecodeError{offset,byte:b0,reason:"truncated D3".into()}); }
            let modrm=bytes[i+1]; let op=(modrm>>3)&7; let (rm,len)=decode_rm16(bytes,i,modrm)?;
            Ok(DecodedInstr{offset,len:len as u16, bytes:bytes[i..i+len].to_vec(), instr:Instr::ShiftRm16Cl{rm,op}})
        }
        0xC0 => {
            if i+3>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated C0".into()});}
            let modrm=bytes[i+1]; let op=(modrm>>3)&7; let (rm,len)=decode_rm8(bytes,i,modrm)?;
            let imm=bytes[i+len];
            Ok(DecodedInstr{offset,len:(len+1) as u16,bytes:bytes[i..i+len+1].to_vec(),instr:Instr::ShiftRm8Imm8{rm,op,count:imm}})
        }
        0xD0 => {
            if i+2>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated D0".into()});}
            let modrm=bytes[i+1]; let op=(modrm>>3)&7; let (rm,len)=decode_rm8(bytes,i,modrm)?;
            Ok(DecodedInstr{offset,len:len as u16,bytes:bytes[i..i+len].to_vec(),instr:Instr::ShiftRm8Imm8{rm,op,count:1}})
        }
        0xD2 => {
            if i+2>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated D2".into()});}
            let modrm=bytes[i+1]; let op=(modrm>>3)&7; let (rm,len)=decode_rm8(bytes,i,modrm)?;
            Ok(DecodedInstr{offset,len:len as u16,bytes:bytes[i..i+len].to_vec(),instr:Instr::ShiftRm8Cl{rm,op}})
        }
        0x81 => {
            if i+2>bytes.len() { return Err(DecodeError{offset,byte:b0,reason:"truncated 81".into()}); }
            let modrm=bytes[i+1]; let op=(modrm>>3)&7; let (rm,len)=decode_rm16(bytes,i,modrm)?;
            if i+len+2>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated 81 imm16".into()});}
            let imm=u16::from_le_bytes([bytes[i+len],bytes[i+len+1]]);
            Ok(DecodedInstr{offset,len:(len+2) as u16, bytes:bytes[i..i+len+2].to_vec(), instr:Instr::AluRm16Imm{rm,op,imm,signed_imm8:false}})
        }
        0x83 => {
            if i+2>bytes.len() { return Err(DecodeError{offset,byte:b0,reason:"truncated 83".into()}); }
            let modrm=bytes[i+1]; let op=(modrm>>3)&7; let (rm,len)=decode_rm16(bytes,i,modrm)?;
            if i+len+1>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated 83 imm8".into()});}
            let imm8=bytes[i+len] as i8 as i16 as u16;
            Ok(DecodedInstr{offset,len:(len+1) as u16, bytes:bytes[i..i+len+1].to_vec(), instr:Instr::AluRm16Imm{rm,op,imm:imm8,signed_imm8:true}})
        }
        0x80 => {
            if i+2>bytes.len() { return Err(DecodeError{offset, byte:b0, reason:"truncated 80".into()}); }
            let modrm=bytes[i+1]; let modb=(modrm>>6)&3; let op=(modrm>>3)&7;
            // preserve legacy decode shape for reg-form XOR (used by existing tests)
            if modb==0b11 && op==6 {
                let rm=reg8_from_code(modrm&7).ok_or_else(|| DecodeError{offset,byte:b0,reason:"bad rm".into()})?;
                if i+3>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated 80 imm8".into()});}
                return Ok(DecodedInstr{offset,len:3,bytes:bytes[i..i+3].to_vec(),instr:Instr::XorReg8Imm8{reg:rm, imm:bytes[i+2]}});
            }
            let (rm,len)=decode_rm8(bytes,i,modrm)?;
            if i+len+1>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated 80 imm8".into()});}
            let imm=bytes[i+len];
            Ok(DecodedInstr{offset,len:(len+1) as u16, bytes:bytes[i..i+len+1].to_vec(), instr:Instr::AluRm8Imm{rm,op,imm}})
        }
        0x88 => {
            if i+2>bytes.len() { return Err(DecodeError{offset,byte:b0,reason:"truncated 88".into()}); }
            let modrm=bytes[i+1]; let src=reg8_from_code((modrm>>3)&7).ok_or_else(|| DecodeError{offset,byte:b0,reason:"bad reg".into()})?;
            let (rm,len)=decode_rm8(bytes,i,modrm)?;
            let instr = match &rm { Rm8::Reg(dst)=>Instr::MovReg8Reg8{dst:dst.clone(),src}, _=>Instr::MovRm8R8{rm,src} };
            Ok(DecodedInstr{offset,len:len as u16, bytes:bytes[i..i+len].to_vec(), instr})
        }
        0x8A => {
            if i+2>bytes.len() { return Err(DecodeError{offset,byte:b0,reason:"truncated 8A".into()}); }
            let modrm=bytes[i+1]; let dst=reg8_from_code((modrm>>3)&7).ok_or_else(|| DecodeError{offset,byte:b0,reason:"bad reg".into()})?;
            let (rm,len)=decode_rm8(bytes,i,modrm)?;
            let instr = match &rm { Rm8::Reg(src)=>Instr::MovReg8Reg8{dst, src:src.clone()}, _=>Instr::MovR8Rm8{dst,rm} };
            Ok(DecodedInstr{offset,len:len as u16, bytes:bytes[i..i+len].to_vec(), instr})
        }
        0x86 => {
            if i+2>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated XCHG r/m8,r8".into()});}
            let modrm=bytes[i+1]; let reg=reg8_from_code((modrm>>3)&7).ok_or_else(|| DecodeError{offset,byte:b0,reason:"bad reg".into()})?;
            let (rm,len)=decode_rm8(bytes,i,modrm)?;
            Ok(DecodedInstr{offset,len:len as u16,bytes:bytes[i..i+len].to_vec(),instr:Instr::XchgRm8Reg8{rm,reg}})
        }
        0x87 => {
            if i+2>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated XCHG r/m16,r16".into()});}
            let modrm=bytes[i+1]; let reg=reg16_from_code((modrm>>3)&7).ok_or_else(|| DecodeError{offset,byte:b0,reason:"bad reg".into()})?;
            let (rm,len)=decode_rm16(bytes,i,modrm)?;
            Ok(DecodedInstr{offset,len:len as u16,bytes:bytes[i..i+len].to_vec(),instr:Instr::XchgRm16Reg16{rm,reg}})
        }
        0x84 => {
            if i+2>bytes.len() { return Err(DecodeError{offset, byte:b0, reason:"truncated TEST r8,r/m8".into()}); }
            let modrm=bytes[i+1]; let reg=reg8_from_code((modrm>>3)&7).ok_or_else(|| DecodeError{offset,byte:b0,reason:"bad reg".into()})?;
            let (rm,len)=decode_rm8(bytes,i,modrm)?;
            let instr = match rm { Rm8::Reg(dst)=>Instr::TestReg8Reg8{dst,src:reg}, Rm8::Mem(ea)=>Instr::TestRm8Reg8{ea,src:reg} };
            Ok(DecodedInstr{offset,len:len as u16,bytes:bytes[i..i+len].to_vec(),instr})
        }
        0x85 => {
            if i+2>bytes.len() { return Err(DecodeError{offset, byte:b0, reason:"truncated TEST r16,r/m16".into()}); }
            let modrm=bytes[i+1]; let reg=reg16_from_code((modrm>>3)&7).ok_or_else(|| DecodeError{offset,byte:b0,reason:"bad reg".into()})?;
            let (rm,len)=decode_rm16(bytes,i,modrm)?;
            let instr = match rm { Rm16::Reg(dst)=>Instr::TestRm16Reg16{dst,src:reg}, Rm16::Mem(ea)=>Instr::TestRm16Reg16Mem{ea,src:reg} };
            Ok(DecodedInstr{offset,len:len as u16,bytes:bytes[i..i+len].to_vec(),instr})
        }
        0xF6 => {
            if i+2>bytes.len() { return Err(DecodeError{offset, byte:b0, reason:"truncated F6".into()}); }
            let modrm=bytes[i+1]; let modb=(modrm>>6)&3; let op=(modrm>>3)&7;
            if modb==0b11 {
                let rm=reg8_from_code(modrm&7).ok_or_else(|| DecodeError{offset,byte:b0,reason:"bad rm".into()})?;
                return match op {
                    0 => { if i+3>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated TEST r8,imm8".into()});} Ok(DecodedInstr{offset,len:3,bytes:bytes[i..i+3].to_vec(),instr:Instr::TestReg8Imm8{reg:rm,imm:bytes[i+2]}}) }
                    2 => Ok(DecodedInstr{offset,len:2,bytes:bytes[i..i+2].to_vec(),instr:Instr::NotReg8{reg:rm}}),
                    3|4|5|6|7 => Ok(DecodedInstr{offset,len:2,bytes:bytes[i..i+2].to_vec(),instr:Instr::UnaryRm8{op,rm:Rm8::Reg(rm)}}),
                    _ => Err(DecodeError{offset,byte:b0,reason:format!("unsupported F6 /{op}")}),
                };
            }
            let (rm,len)=decode_rm8(bytes,i,modrm)?;
            match op {
                0 => { if i+len+1>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated TEST r/m8,imm8".into()});} let imm=bytes[i+len]; Ok(DecodedInstr{offset,len:(len+1) as u16,bytes:bytes[i..i+len+1].to_vec(),instr:Instr::TestRm8Imm8{rm,imm}}) }
                2 => Ok(DecodedInstr{offset,len:len as u16,bytes:bytes[i..i+len].to_vec(),instr:Instr::NotRm8{rm}}),
                3|4|5|6|7 => Ok(DecodedInstr{offset,len:len as u16,bytes:bytes[i..i+len].to_vec(),instr:Instr::UnaryRm8{op,rm}}),
                _ => Err(DecodeError{offset,byte:b0,reason:format!("unsupported F6 /{op} modrm 0x{modrm:02X}")}),
            }
        }
        0xC4 => {
            if i+2>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated LES".into()});}
            let modrm=bytes[i+1]; let dst=reg16_from_code((modrm>>3)&7).ok_or_else(|| DecodeError{offset,byte:b0,reason:"bad reg".into()})?;
            let (rm,len)=decode_rm16(bytes,i,modrm)?;
            if matches!(rm, Rm16::Reg(_)) { return Err(DecodeError{offset,byte:b0,reason:"LES requires memory operand".into()}); }
            Ok(DecodedInstr{offset,len:len as u16,bytes:bytes[i..i+len].to_vec(),instr:Instr::Les{dst,rm}})
        }
        0xC5 => {
            if i+2>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated LDS".into()});}
            let modrm=bytes[i+1]; let dst=reg16_from_code((modrm>>3)&7).ok_or_else(|| DecodeError{offset,byte:b0,reason:"bad reg".into()})?;
            let (rm,len)=decode_rm16(bytes,i,modrm)?;
            if matches!(rm, Rm16::Reg(_)) { return Err(DecodeError{offset,byte:b0,reason:"LDS requires memory operand".into()}); }
            Ok(DecodedInstr{offset,len:len as u16,bytes:bytes[i..i+len].to_vec(),instr:Instr::Lds{dst,rm}})
        }
        0xC2 => {
            if i+3>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated RET imm16".into()});}
            let imm=u16::from_le_bytes([bytes[i+1],bytes[i+2]]);
            Ok(DecodedInstr{offset,len:3,bytes:bytes[i..i+3].to_vec(),instr:Instr::RetImm16{imm}})
        }
        0xC3 => {
            Ok(DecodedInstr{offset, len:1, bytes: bytes[i..i+1].to_vec(), instr: Instr::RetNear})
        }
        0xFA => Ok(DecodedInstr{offset, len:1, bytes: bytes[i..i+1].to_vec(), instr: Instr::Cli}),
        0xFB => Ok(DecodedInstr{offset, len:1, bytes: bytes[i..i+1].to_vec(), instr: Instr::Sti}),
        0xFC => Ok(DecodedInstr{offset, len:1, bytes: bytes[i..i+1].to_vec(), instr: Instr::Cld}),
        0xFD => Ok(DecodedInstr{offset, len:1, bytes: bytes[i..i+1].to_vec(), instr: Instr::Std}),
        0xF5 => Ok(DecodedInstr{offset, len:1, bytes: bytes[i..i+1].to_vec(), instr: Instr::Cmc}),
        0xD7 => Ok(DecodedInstr{offset, len:1, bytes: bytes[i..i+1].to_vec(), instr: Instr::Xlat}),
        0xF8 => Ok(DecodedInstr{offset, len:1, bytes: bytes[i..i+1].to_vec(), instr: Instr::Clc}),
        0xF4 => Ok(DecodedInstr{offset, len:1, bytes: bytes[i..i+1].to_vec(), instr: Instr::Hlt}),
        0xF9 => Ok(DecodedInstr{offset, len:1, bytes: bytes[i..i+1].to_vec(), instr: Instr::Stc}),
        0x0F => {
            if i+2>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated 0F prefix".into()});}
            let b1 = bytes[i+1];
            match b1 {
                0x80..=0x8F => {
                    if i+4>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated 0F Jcc near16".into()});}
                    let disp = i16::from_le_bytes([bytes[i+2], bytes[i+3]]);
                    let next = offset.wrapping_add(4);
                    let target = (next as i32 + disp as i32) as u16;
                    Ok(DecodedInstr{offset,len:4,bytes:bytes[i..i+4].to_vec(),instr:Instr::JccNear16{cond:b1-0x80, disp, target}})
                }
                0xAF => {
                    if i+3>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated IMUL r16,r/m16".into()});}
                    let modrm=bytes[i+2]; let dst=reg16_from_code((modrm>>3)&7).ok_or_else(|| DecodeError{offset,byte:b0,reason:"bad reg".into()})?;
                    let (rm,len2)=decode_rm16(bytes,i+1,modrm)?;
                    let total=(1+len2) as u16;
                    Ok(DecodedInstr{offset,len:total,bytes:bytes[i..i+1+len2].to_vec(),instr:Instr::ImulRegRm16{dst,rm}})
                }
                0xB6 => {
                    if i+3>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated MOVZX r16,r/m8".into()});}
                    let modrm=bytes[i+2]; let dst=reg16_from_code((modrm>>3)&7).ok_or_else(|| DecodeError{offset,byte:b0,reason:"bad reg".into()})?;
                    let (rm,len2)=decode_rm8(bytes,i+1,modrm)?;
                    let total = (1 + len2) as u16;
                    Ok(DecodedInstr{offset,len:total,bytes:bytes[i..i+1+len2].to_vec(),instr:Instr::MovzxReg16Rm8{dst,rm}})
                }
                0xB7 => {
                    if i+3>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated MOVZX r16,r/m16".into()});}
                    let modrm=bytes[i+2]; let dst=reg16_from_code((modrm>>3)&7).ok_or_else(|| DecodeError{offset,byte:b0,reason:"bad reg".into()})?;
                    let (rm,len2)=decode_rm16(bytes,i+1,modrm)?;
                    let total = (1 + len2) as u16;
                    Ok(DecodedInstr{offset,len:total,bytes:bytes[i..i+1+len2].to_vec(),instr:Instr::MovzxReg16Rm16{dst,rm}})
                }
                0xBE => {
                    if i+3>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated MOVSX r16,r/m8".into()});}
                    let modrm=bytes[i+2]; let dst=reg16_from_code((modrm>>3)&7).ok_or_else(|| DecodeError{offset,byte:b0,reason:"bad reg".into()})?;
                    let (rm,len2)=decode_rm8(bytes,i+1,modrm)?;
                    let total = (1 + len2) as u16;
                    Ok(DecodedInstr{offset,len:total,bytes:bytes[i..i+1+len2].to_vec(),instr:Instr::MovsxReg16Rm8{dst,rm}})
                }
                0xBF => {
                    if i+3>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated MOVSX r16,r/m16".into()});}
                    let modrm=bytes[i+2]; let dst=reg16_from_code((modrm>>3)&7).ok_or_else(|| DecodeError{offset,byte:b0,reason:"bad reg".into()})?;
                    let (rm,len2)=decode_rm16(bytes,i+1,modrm)?;
                    let total = (1 + len2) as u16;
                    Ok(DecodedInstr{offset,len:total,bytes:bytes[i..i+1+len2].to_vec(),instr:Instr::MovsxReg16Rm16{dst,rm}})
                }
                0xA0 => Ok(DecodedInstr{offset,len:2,bytes:bytes[i..i+2].to_vec(),instr:Instr::PushSeg{seg:4}}), // PUSH FS (fail-closed semantically later)
                0xA1 => Ok(DecodedInstr{offset,len:2,bytes:bytes[i..i+2].to_vec(),instr:Instr::PopSeg{seg:4}}),
                0xA8 => Ok(DecodedInstr{offset,len:2,bytes:bytes[i..i+2].to_vec(),instr:Instr::PushSeg{seg:5}}), // PUSH GS
                0xA9 => Ok(DecodedInstr{offset,len:2,bytes:bytes[i..i+2].to_vec(),instr:Instr::PopSeg{seg:5}}),
                _ => Err(DecodeError{offset,byte:b0,reason:format!("unsupported 0F {:02X}", b1)}),
            }
        }
        0xA4 => Ok(DecodedInstr{offset,len:1,bytes:bytes[i..i+1].to_vec(),instr:Instr::Movsb}),
        0xA5 => Ok(DecodedInstr{offset,len:1,bytes:bytes[i..i+1].to_vec(),instr:Instr::Movsw}),
        0xA6 => Ok(DecodedInstr{offset,len:1,bytes:bytes[i..i+1].to_vec(),instr:Instr::Cmpsb}),
        0xA7 => Ok(DecodedInstr{offset,len:1,bytes:bytes[i..i+1].to_vec(),instr:Instr::Cmpsw}),
        0xAA => Ok(DecodedInstr{offset,len:1,bytes:bytes[i..i+1].to_vec(),instr:Instr::Stosb}),
        0xAB => Ok(DecodedInstr{offset,len:1,bytes:bytes[i..i+1].to_vec(),instr:Instr::Stosw}),
        0xAC => Ok(DecodedInstr{offset,len:1,bytes:bytes[i..i+1].to_vec(),instr:Instr::Lodsb}),
        0xAD => Ok(DecodedInstr{offset,len:1,bytes:bytes[i..i+1].to_vec(),instr:Instr::Lodsw}),
        0xAE => Ok(DecodedInstr{offset,len:1,bytes:bytes[i..i+1].to_vec(),instr:Instr::Scasb}),
        0xAF => Ok(DecodedInstr{offset,len:1,bytes:bytes[i..i+1].to_vec(),instr:Instr::Scasw}),
        0xF2 => {
            if i+2>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated REPNE prefix".into()});}
            match bytes[i+1] {
                0xA6 => Ok(DecodedInstr{offset,len:2,bytes:bytes[i..i+2].to_vec(),instr:Instr::UnsupportedOp{name:"REPNE CMPSB"}}),
                0xA7 => Ok(DecodedInstr{offset,len:2,bytes:bytes[i..i+2].to_vec(),instr:Instr::UnsupportedOp{name:"REPNE CMPSW"}}),
                0xAE => Ok(DecodedInstr{offset,len:2,bytes:bytes[i..i+2].to_vec(),instr:Instr::UnsupportedOp{name:"REPNE SCASB"}}),
                0xAF => Ok(DecodedInstr{offset,len:2,bytes:bytes[i..i+2].to_vec(),instr:Instr::UnsupportedOp{name:"REPNE SCASW"}}),
                b1 => Err(DecodeError{offset,byte:b0,reason:format!("unsupported REPNE prefix 0xF2 {:02X}", b1)}),
            }
        }
        0xF3 => {
            if i+2>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated REP prefix".into()});}
            match bytes[i+1] {
                0xAA => Ok(DecodedInstr{offset,len:2,bytes:bytes[i..i+2].to_vec(),instr:Instr::RepStosb}),
                0xAB => Ok(DecodedInstr{offset,len:2,bytes:bytes[i..i+2].to_vec(),instr:Instr::RepStosw}),
                0xA4 => Ok(DecodedInstr{offset,len:2,bytes:bytes[i..i+2].to_vec(),instr:Instr::RepMovsb}),
                0xA5 => Ok(DecodedInstr{offset,len:2,bytes:bytes[i..i+2].to_vec(),instr:Instr::RepMovsw}),
                0xA6 => Ok(DecodedInstr{offset,len:2,bytes:bytes[i..i+2].to_vec(),instr:Instr::UnsupportedOp{name:"REPE CMPSB"}}),
                0xA7 => Ok(DecodedInstr{offset,len:2,bytes:bytes[i..i+2].to_vec(),instr:Instr::UnsupportedOp{name:"REPE CMPSW"}}),
                0xAE => Ok(DecodedInstr{offset,len:2,bytes:bytes[i..i+2].to_vec(),instr:Instr::UnsupportedOp{name:"REPE SCASB"}}),
                0xAF => Ok(DecodedInstr{offset,len:2,bytes:bytes[i..i+2].to_vec(),instr:Instr::UnsupportedOp{name:"REPE SCASW"}}),
                0x66 => {
                    if i+3>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated F3 66 prefix".into()});}
                    match bytes[i+2] {
                        0xAB => Ok(DecodedInstr{offset,len:3,bytes:bytes[i..i+3].to_vec(),instr:Instr::UnsupportedOp{name:"REP STOSD"}}),
                        0xA5 => Ok(DecodedInstr{offset,len:3,bytes:bytes[i..i+3].to_vec(),instr:Instr::UnsupportedOp{name:"REP MOVSD"}}),
                        0xAF => Ok(DecodedInstr{offset,len:3,bytes:bytes[i..i+3].to_vec(),instr:Instr::UnsupportedOp{name:"REP SCASD"}}),
                        0xA7 => Ok(DecodedInstr{offset,len:3,bytes:bytes[i..i+3].to_vec(),instr:Instr::UnsupportedOp{name:"REP CMPSD"}}),
                        b2 => Err(DecodeError{offset,byte:b0,reason:format!("unsupported REP prefix 0xF3 66 {:02X}", b2)}),
                    }
                }
                b1 => Err(DecodeError{offset,byte:b0,reason:format!("unsupported REP prefix 0xF3 {:02X}", b1)}),
            }
        }
        0xCC => Ok(DecodedInstr{offset,len:1,bytes:bytes[i..i+1].to_vec(),instr:Instr::IntImm8{imm:3}}),
        0xCD => { if i+2>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated INT imm8".into()});} Ok(DecodedInstr{offset,len:2,bytes:bytes[i..i+2].to_vec(),instr:Instr::IntImm8{imm:bytes[i+1]}}) }
        0x9A => { if i+5>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated CALL far".into()});} let off=u16::from_le_bytes([bytes[i+1],bytes[i+2]]); let seg=u16::from_le_bytes([bytes[i+3],bytes[i+4]]); Ok(DecodedInstr{offset,len:5,bytes:bytes[i..i+5].to_vec(),instr:Instr::CallFar{off,seg}}) }
        0x9C => Ok(DecodedInstr{offset,len:1,bytes:bytes[i..i+1].to_vec(),instr:Instr::Pushf}),
        0x9D => Ok(DecodedInstr{offset,len:1,bytes:bytes[i..i+1].to_vec(),instr:Instr::Popf}),
        0x9E => Ok(DecodedInstr{offset,len:1,bytes:bytes[i..i+1].to_vec(),instr:Instr::Sahf}),
        0x9F => Ok(DecodedInstr{offset,len:1,bytes:bytes[i..i+1].to_vec(),instr:Instr::Lahf}),
        0x60 => Ok(DecodedInstr{offset,len:1,bytes:bytes[i..i+1].to_vec(),instr:Instr::Pusha}),
        0x61 => Ok(DecodedInstr{offset,len:1,bytes:bytes[i..i+1].to_vec(),instr:Instr::Popa}),
        0x62 => { if i+2>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated BOUND".into()});} let modrm=bytes[i+1]; let reg=reg16_from_code((modrm>>3)&7).ok_or_else(|| DecodeError{offset,byte:b0,reason:"bad reg".into()})?; let (rm,len)=decode_rm16(bytes,i,modrm)?; Ok(DecodedInstr{offset,len:len as u16,bytes:bytes[i..i+len].to_vec(),instr:Instr::Bound{reg,rm}}) }
        0xD4 => { if i+2>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated AAM".into()});} Ok(DecodedInstr{offset,len:2,bytes:bytes[i..i+2].to_vec(),instr:Instr::Aam{imm:bytes[i+1]}}) }
        0xD5 => { if i+2>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated AAD".into()});} Ok(DecodedInstr{offset,len:2,bytes:bytes[i..i+2].to_vec(),instr:Instr::Aad{imm:bytes[i+1]}}) }
        0xC8 => {
            if i+4>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated ENTER".into()});}
            let imm16=u16::from_le_bytes([bytes[i+1],bytes[i+2]]);
            let imm8=bytes[i+3];
            Ok(DecodedInstr{offset,len:4,bytes:bytes[i..i+4].to_vec(),instr:Instr::Enter{imm16,imm8}})
        }
        0xC9 => Ok(DecodedInstr{offset,len:1,bytes:bytes[i..i+1].to_vec(),instr:Instr::Leave}),
        0xCA => {
            if i+3>bytes.len(){return Err(DecodeError{offset,byte:b0,reason:"truncated RETF imm16".into()});}
            let imm=u16::from_le_bytes([bytes[i+1],bytes[i+2]]);
            Ok(DecodedInstr{offset,len:3,bytes:bytes[i..i+3].to_vec(),instr:Instr::RetfImm16{imm}})
        }
        0xCB => Ok(DecodedInstr{offset,len:1,bytes:bytes[i..i+1].to_vec(),instr:Instr::RetFar}),
        0xCF => Ok(DecodedInstr{offset,len:1,bytes:bytes[i..i+1].to_vec(),instr:Instr::Iret}),
        _ => Err(DecodeError{offset, byte:b0, reason:format!("unsupported opcode 0x{b0:02X}")}),
    }
}

pub fn decode_range(bytes: &[u8], start: u16, end_inclusive: u16) -> Result<Vec<DecodedInstr>, DecodeError> {
    let mut out = Vec::new();
    let mut off = start;
    let end = end_inclusive as usize;
    while (off as usize) <= end {
        let ins = decode_one(bytes, off)?;
        let next = off.wrapping_add(ins.len);
        out.push(ins);
        if (off as usize) == end { break; }
        off = next;
        if (off as usize) > end + 1 {
            return Err(DecodeError{offset: off, byte: 0, reason: "decode overran end of range".into()});
        }
    }
    let last = out.last().ok_or_else(|| DecodeError{offset:start, byte:0, reason:"empty decode".into()})?;
    let next = last.offset.wrapping_add(last.len);
    if next as usize != end + 1 {
        return Err(DecodeError{offset: next, byte: 0, reason: format!("decode ended at 0x{next:04X}, expected 0x{:04X}", end+1)});
    }
    Ok(out)
}
