use lv1_static_recomp::decoder::{decode_one, Instr};
use lv1_static_recomp::ir::{lower, IrOp};

#[test]
fn or_r8_imm8_decodes_and_lowers() {
    // 80 CB 00 => OR BL, 0x00 (mod=11 op=1 rm=BL)
    let bytes = vec![0x80, 0xCB, 0x00];
    let d = decode_one(&bytes, 0).unwrap();
    match d.instr {
        Instr::AluRm8Imm { op, .. } => assert_eq!(op, 1),
        other => panic!("expected AluRm8Imm, got {other:?}"),
    }
    let ir = lower(&[d]).unwrap();
    assert!(matches!(ir.instrs[0].op, IrOp::AluReg8Imm { op: 1, .. }));
}
