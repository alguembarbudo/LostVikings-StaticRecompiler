use lv1_static_recomp::decoder::Instr;
use lv1_static_recomp::ir::IrOp;
use lv1_static_recomp::{codegen_aarch64, codegen_c, decode_candidate_b, lower_candidate_b, CANDIDATE_B_BYTES, CANDIDATE_B_END, CANDIDATE_B_START};

#[test]
fn decode_candidate_b_shape() {
    let decoded = decode_candidate_b().expect("decode");
    assert_eq!(decoded.len(), 12);
    assert_eq!(decoded[0].offset, CANDIDATE_B_START);
    assert!(matches!(decoded[0].instr, Instr::MovMemAbsImm8 { addr: 0x032E, imm: 0x00 }));
    assert!(matches!(decoded[1].instr, Instr::MovMemAbsImm8 { addr: 0x0028, imm: 0x00 }));
    assert!(matches!(decoded[9].instr, Instr::MovMemAbsImm16 { addr: 0x25AF, imm: 0xFFFF }));
    assert!(matches!(decoded[10].instr, Instr::MovMemAbsImm16 { addr: 0x03C2, imm: 0xFFFF }));
    assert!(matches!(decoded[11].instr, Instr::RetNear));
    let end_next = decoded.last().unwrap().offset + decoded.last().unwrap().len;
    assert_eq!(end_next, CANDIDATE_B_END + 1);
    let total: usize = decoded.iter().map(|d| d.len as usize).sum();
    assert_eq!(total, CANDIDATE_B_BYTES.len());
}

#[test]
fn lower_candidate_b_ops() {
    let irp = lower_candidate_b().expect("lower");
    assert_eq!(irp.start_offset, CANDIDATE_B_START);
    assert_eq!(irp.instrs.len(), 12);
    assert!(matches!(irp.instrs[0].op, IrOp::StoreImm8 { addr: 0x032E, imm: 0x00 }));
    assert!(matches!(irp.instrs[2].op, IrOp::StoreImm16 { addr: 0x03D4, imm: 0x0000 }));
    assert!(matches!(irp.instrs[10].op, IrOp::StoreImm16 { addr: 0x03C2, imm: 0xFFFF }));
    assert!(matches!(irp.instrs[11].op, IrOp::RetNear));
}

#[test]
fn emit_c_candidate_b() {
    let irp = lower_candidate_b().expect("lower");
    let opts = codegen_c::CodegenOptions { function_name: "candidate_b".into(), entry_offset: CANDIDATE_B_START, allow_call_failfast_stub: false, emit_real_calls: false };
    let c = codegen_c::generate_c(&irp, &opts).expect("emit c");
    assert!(c.contains("void candidate_b(GuestState* s"));
    assert!(c.contains("guest_write8(mem, mem_len, s->ds, 0x032E, 0x00u)"));
    assert!(c.contains("guest_write16(mem, mem_len, s->ds, 0x25AF, 0xFFFFu)"));
    assert!(c.contains("loc_2CE3:"));
    assert!(c.contains("guest_ret_near"));
}

#[test]
fn emit_aarch64_candidate_b() {
    let irp = lower_candidate_b().expect("lower");
    let opts = codegen_aarch64::AArch64Options { function_name: "candidate_b".into(), entry_offset: CANDIDATE_B_START, allow_call_failfast_stub: false };
    let asm = codegen_aarch64::generate_aarch64(&irp, &opts).expect("emit aarch64");
    assert!(asm.contains(".global candidate_b"));
    assert!(asm.contains("candidate_b:"));
    assert!(asm.contains("strb w11, [x14]")); // byte store
    assert!(asm.contains("mov w11, #0xFFFF"));
}
