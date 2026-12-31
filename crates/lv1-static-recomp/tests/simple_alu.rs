use lv1_static_recomp::decoder::{decode_range, Instr, X86Reg8};
use lv1_static_recomp::ir::{lower, IrOp, Reg8};

#[test]
fn decode_lower_simple_alu_and_jmp() {
    // EB 02 JMP +2 (to 0x14), 3D 34 12 CMP AX,1234, A9 FF 00 TEST AX,00FF, 3C 7F CMP AL,7F, B4 12 MOV AH,12
    let bytes: Vec<u8> = vec![
        0xEB, 0x02,             // JMP +2 -> 0x14
        0x90, 0x90,             // NOP NOP (not decoded, but bytes present)
        0x3D, 0x34, 0x12,       // CMP AX,0x1234
        0xA9, 0xFF, 0x00,       // TEST AX,0x00FF
        0x3C, 0x7F,             // CMP AL,0x7F
        0xB4, 0x12,             // MOV AH,0x12
    ];
    let mut buf = vec![0u8; 0x40];
    buf[0x10..0x10+bytes.len()].copy_from_slice(&bytes);
    let d = decode_range(&buf, 0x10, 0x11).unwrap(); // just JMP
    assert!(matches!(d[0].instr, Instr::JmpRel8{disp:2, target:0x14}));
    let ir = lower(&d).unwrap();
    assert!(matches!(ir.instrs[0].op, IrOp::Jmp{target_offset:0x14}));

    let d2 = decode_range(&buf, 0x14, 0x1D).unwrap();
    assert!(matches!(d2[0].instr, Instr::CmpAxImm16{imm:0x1234}));
    assert!(matches!(d2[1].instr, Instr::TestAxImm16{imm:0x00FF}));
    assert!(matches!(d2[2].instr, Instr::CmpAlImm8{imm:0x7F}));
    assert!(matches!(d2[3].instr, Instr::MovReg8Imm8{reg:X86Reg8::AH, imm:0x12}));
    let ir2 = lower(&d2).unwrap();
    assert!(matches!(ir2.instrs[0].op, IrOp::CmpAxImm16{imm:0x1234}));
    assert!(matches!(ir2.instrs[1].op, IrOp::TestAxImm16{imm:0x00FF}));
    assert!(matches!(ir2.instrs[2].op, IrOp::CmpAlImm8{imm:0x7F}));
    assert!(matches!(ir2.instrs[3].op, IrOp::MovReg8Imm8{reg:Reg8::AH, imm:0x12}));
}
