use lv1_static_recomp::{codegen_aarch64, codegen_c, decode_candidate_bytes, lower_candidate_bytes,
    CANDIDATE_C_BYTES, CANDIDATE_C_END, CANDIDATE_C_START,
    CANDIDATE_D_BYTES, CANDIDATE_D_END, CANDIDATE_D_START,
    CANDIDATE_E_BYTES, CANDIDATE_E_END, CANDIDATE_E_START,
    CANDIDATE_F_BYTES, CANDIDATE_F_END, CANDIDATE_F_START,
    CANDIDATE_G_BYTES, CANDIDATE_G_END, CANDIDATE_G_START,
};
use lv1_static_recomp::decoder::Instr;
use lv1_static_recomp::ir::IrOp;

fn check(name:&str, start:u16, end:u16, bytes:&[u8], expect_n:usize) {
    let dec = decode_candidate_bytes(start,end,bytes).unwrap_or_else(|e| panic!("{name} decode: {e}"));
    assert_eq!(dec.len(), expect_n, "{name} count");
    assert_eq!(dec.first().unwrap().offset, start, "{name} start");
    let next = dec.last().unwrap().offset + dec.last().unwrap().len;
    assert_eq!(next, end + 1, "{name} end");
    let total: usize = dec.iter().map(|d| d.len as usize).sum();
    assert_eq!(total, bytes.len(), "{name} bytes");
    assert!(matches!(dec.last().unwrap().instr, Instr::RetNear), "{name} ends with ret");
    let irp = lower_candidate_bytes(start,end,bytes).unwrap_or_else(|e| panic!("{name} lower: {e}"));
    assert_eq!(irp.start_offset, start);
    assert_eq!(irp.instrs.len(), expect_n);
    assert!(matches!(irp.instrs.last().unwrap().op, IrOp::RetNear));
    let c = codegen_c::generate_c(&irp, &codegen_c::CodegenOptions{ function_name: name.into(), entry_offset:start, allow_call_failfast_stub:false, emit_real_calls:false }).unwrap_or_else(|e| panic!("{name} c: {e}"));
    assert!(c.contains("guest_ret_near"));
    let asm = codegen_aarch64::generate_aarch64(&irp, &codegen_aarch64::AArch64Options{ function_name: name.into(), entry_offset:start, allow_call_failfast_stub:false }).unwrap_or_else(|e| panic!("{name} asm: {e}"));
    assert!(asm.contains(&format!(".global {name}")));
}

#[test] fn candidate_c_init_2c12() { check("candidate_c", CANDIDATE_C_START, CANDIDATE_C_END, CANDIDATE_C_BYTES, 25); }
#[test] fn candidate_d_init_11df() { check("candidate_d", CANDIDATE_D_START, CANDIDATE_D_END, CANDIDATE_D_BYTES, 8); }
#[test] fn candidate_e_init_2d07() { check("candidate_e", CANDIDATE_E_START, CANDIDATE_E_END, CANDIDATE_E_BYTES, 7); }
#[test] fn candidate_f_init_200a() { check("candidate_f", CANDIDATE_F_START, CANDIDATE_F_END, CANDIDATE_F_BYTES, 4); }
#[test] fn candidate_g_init_1559() { 
    check("candidate_g", CANDIDATE_G_START, CANDIDATE_G_END, CANDIDATE_G_BYTES, 4);
    let irp = lower_candidate_bytes(CANDIDATE_G_START, CANDIDATE_G_END, CANDIDATE_G_BYTES).unwrap();
    assert!(matches!(irp.instrs[0].op, IrOp::StoreAxMem16 { addr: 0x15B1 }));
}

use lv1_static_recomp::{
    CANDIDATE_H_BYTES, CANDIDATE_H_END, CANDIDATE_H_START,
    CANDIDATE_I_BYTES, CANDIDATE_I_END, CANDIDATE_I_START,
    CANDIDATE_J_BYTES, CANDIDATE_J_END, CANDIDATE_J_START,
    CANDIDATE_K_BYTES, CANDIDATE_K_END, CANDIDATE_K_START,
};

#[test] fn candidate_h_init_154a() { check("candidate_h", CANDIDATE_H_START, CANDIDATE_H_END, CANDIDATE_H_BYTES, 9); }
#[test] fn candidate_i_init_67e0() { check("candidate_i", CANDIDATE_I_START, CANDIDATE_I_END, CANDIDATE_I_BYTES, 10); }
#[test] fn candidate_j_init_1b98() { check("candidate_j", CANDIDATE_J_START, CANDIDATE_J_END, CANDIDATE_J_BYTES, 5); }
#[test] fn candidate_k_init_2db7() { check("candidate_k", CANDIDATE_K_START, CANDIDATE_K_END, CANDIDATE_K_BYTES, 4); }
