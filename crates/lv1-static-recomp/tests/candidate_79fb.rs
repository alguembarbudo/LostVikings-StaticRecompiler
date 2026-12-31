use lv1_static_recomp::decoder::{decode_range, Instr, X86Reg8, X86Reg16};
use lv1_static_recomp::ir::{lower, IrOp, Reg8, Reg16};

#[test]
fn decode_lower_jne_jcxz_loope() {
    // JNE +0x02, JCXZ +0x00, LOOPE -2
    let mut bytes = vec![0u8; 0x20];
    bytes[0x10] = 0x75; bytes[0x11] = 0x02; // JNE to 0x14
    bytes[0x12] = 0xE3; bytes[0x13] = 0x00; // JCXZ to 0x14
    bytes[0x14] = 0xE1; bytes[0x15] = 0xFC; // LOOPE to 0x12
    let d = decode_range(&bytes, 0x10, 0x15).unwrap();
    assert!(matches!(d[0].instr, Instr::JneRel8{disp:2, target:0x14}));
    assert!(matches!(d[1].instr, Instr::JcxzRel8{disp:0, target:0x14}));
    assert!(matches!(d[2].instr, Instr::LoopeRel8{disp:-4, target:0x12}));
    let ir = lower(&d).unwrap();
    assert!(matches!(ir.instrs[0].op, IrOp::Jne{target_offset:0x14, fallthrough_offset:0x12}));
    assert!(matches!(ir.instrs[1].op, IrOp::Jcxz{target_offset:0x14, fallthrough_offset:0x14}));
    assert!(matches!(ir.instrs[2].op, IrOp::Loope{target_offset:0x12, fallthrough_offset:0x16}));
}

#[test]
fn decode_lower_79fb_shape_ops() {
    // MOV CX,[0xA39E]; OUT DX,AL; IN AL,DX; NOT AL; TEST AL,03; AND AL,03; MOV AH,AL; XOR AH,03; TEST AH,AL; CLC
    let bytes: Vec<u8> = vec![
        0x8B,0x0E,0x9E,0xA3, // MOV CX,[A39E]
        0xEE,                // OUT DX,AL
        0xEC,                // IN AL,DX
        0xF6,0xD0,           // NOT AL
        0xA8,0x03,           // TEST AL,03
        0x24,0x03,           // AND AL,03
        0x8A,0xE0,           // MOV AH,AL
        0x80,0xF4,0x03,      // XOR AH,03
        0x84,0xC4,           // TEST AH,AL
        0xF8,                // CLC
    ];
    let mut buf = vec![0u8; 0x30];
    buf[0x10..0x10+bytes.len()].copy_from_slice(&bytes);
    let end = (0x10 + bytes.len() - 1) as u16;
    let d = decode_range(&buf, 0x10, end).unwrap();
    assert!(matches!(d[0].instr, Instr::MovRegMemAbs16{reg:X86Reg16::CX, addr:0xA39E}));
    assert!(matches!(d[1].instr, Instr::OutDxAl));
    assert!(matches!(d[2].instr, Instr::InAlDx));
    assert!(matches!(d[3].instr, Instr::NotReg8{reg:X86Reg8::AL}));
    assert!(matches!(d[4].instr, Instr::TestAlImm8{imm:0x03}));
    assert!(matches!(d[5].instr, Instr::AndAlImm8{imm:0x03}));
    assert!(matches!(d[6].instr, Instr::MovReg8Reg8{dst:X86Reg8::AH, src:X86Reg8::AL}));
    assert!(matches!(d[7].instr, Instr::XorReg8Imm8{reg:X86Reg8::AH, imm:0x03}));
    assert!(matches!(d[8].instr, Instr::TestReg8Reg8{dst:X86Reg8::AH, src:X86Reg8::AL})); // 84 C4 = TEST AH,AL
    assert!(matches!(d[9].instr, Instr::Clc));
    let ir = lower(&d).unwrap();
    assert!(matches!(ir.instrs[0].op, IrOp::LoadRegMem16{reg:Reg16::CX, addr:0xA39E}));
    assert!(matches!(ir.instrs[1].op, IrOp::OutDxAl));
    assert!(matches!(ir.instrs[2].op, IrOp::InAlDx));
    assert!(matches!(ir.instrs[3].op, IrOp::NotReg8{reg:Reg8::AL}));
    assert!(matches!(ir.instrs[4].op, IrOp::TestAlImm8{imm:0x03}));
    assert!(matches!(ir.instrs[5].op, IrOp::AndAlImm8{imm:0x03}));
    assert!(matches!(ir.instrs[6].op, IrOp::MovReg8Reg8{dst:Reg8::AH, src:Reg8::AL}));
    assert!(matches!(ir.instrs[7].op, IrOp::XorReg8Imm8{reg:Reg8::AH, imm:0x03}));
    assert!(matches!(ir.instrs[8].op, IrOp::TestReg8Reg8{dst:Reg8::AH, src:Reg8::AL}));
    assert!(matches!(ir.instrs[9].op, IrOp::Clc));
}
