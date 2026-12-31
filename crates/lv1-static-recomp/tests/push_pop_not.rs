use lv1_static_recomp::decoder::{decode_range, Instr, X86Reg16, X86Reg8};
use lv1_static_recomp::ir::{lower, IrOp, Reg16, Reg8};

#[test]
fn decode_lower_push_pop_not_testmem8() {
    let mut buf = vec![0u8; 0x40];
    // 1E PUSH DS, 56 PUSH SI, 5E POP SI, 1F POP DS, F7 D0 NOT AX, F6 06 34 12 80 TEST byte ptr [0x1234],0x80
    let bytes: Vec<u8> = vec![0x1E, 0x56, 0x5E, 0x1F, 0xF7, 0xD0, 0xF6, 0x06, 0x34, 0x12, 0x80];
    buf[0x10..0x10+bytes.len()].copy_from_slice(&bytes);
    let d = decode_range(&buf, 0x10, 0x1A).unwrap();
    assert!(matches!(d[0].instr, Instr::PushSeg{seg:3}));
    assert!(matches!(d[1].instr, Instr::PushReg16{reg:X86Reg16::SI}));
    assert!(matches!(d[2].instr, Instr::PopReg16{reg:X86Reg16::SI}));
    assert!(matches!(d[3].instr, Instr::PopSeg{seg:3}));
    assert!(matches!(d[4].instr, Instr::NotReg16{reg:X86Reg16::AX}));
    assert!(matches!(d[5].instr, Instr::TestRm8Imm8{rm: lv1_static_recomp::decoder::Rm8::Mem(lv1_static_recomp::decoder::Ea16::Disp16(0x1234)), imm:0x80}));
    let ir = lower(&d).unwrap();
    assert!(matches!(ir.instrs[0].op, IrOp::PushSeg{seg:3}));
    assert!(matches!(ir.instrs[1].op, IrOp::PushReg16{reg:Reg16::SI}));
    assert!(matches!(ir.instrs[2].op, IrOp::PopReg16{reg:Reg16::SI}));
    assert!(matches!(ir.instrs[3].op, IrOp::PopSeg{seg:3}));
    assert!(matches!(ir.instrs[4].op, IrOp::NotReg16{reg:Reg16::AX}));
    assert!(matches!(ir.instrs[5].op, IrOp::TestMem8Imm8{addr:0x1234, imm:0x80}));
}
