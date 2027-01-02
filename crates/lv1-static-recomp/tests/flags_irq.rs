
use lv1_static_recomp::decoder::{self, Instr};
use lv1_static_recomp::ir::{self, IrOp};
use lv1_static_recomp::{codegen_aarch64, codegen_c};

#[test]
fn decode_and_lower_cli_sti_clc_stc() {
    let bytes = [0xFAu8, 0xFB, 0xF8, 0xF9, 0xC3];
    let mut buf = vec![0u8; 0x200];
    buf[0x100..0x105].copy_from_slice(&bytes);
    let dec = decoder::decode_range(&buf, 0x100, 0x104).unwrap();
    assert!(matches!(dec[0].instr, Instr::Cli));
    assert!(matches!(dec[1].instr, Instr::Sti));
    assert!(matches!(dec[2].instr, Instr::Clc));
    assert!(matches!(dec[3].instr, Instr::Stc));
    let irp = ir::lower(&dec).unwrap();
    assert!(matches!(irp.instrs[0].op, IrOp::Cli));
    assert!(matches!(irp.instrs[1].op, IrOp::Sti));
    assert!(matches!(irp.instrs[2].op, IrOp::Clc));
    assert!(matches!(irp.instrs[3].op, IrOp::Stc));
    let c = codegen_c::generate_c(&irp, &codegen_c::CodegenOptions{ function_name:"f".into(), entry_offset:0x100, allow_call_failfast_stub:false, emit_real_calls:false }).unwrap();
    assert!(c.contains("guest_irq_cli"));
    assert!(c.contains("guest_irq_sti"));
    assert!(c.contains("guest_irq_instruction_retired"));
    assert!(c.contains("s->cf=0"));
    assert!(c.contains("s->cf=1"));
    let asm = codegen_aarch64::generate_aarch64(&irp, &codegen_aarch64::AArch64Options{ function_name:"f".into(), entry_offset:0x100, allow_call_failfast_stub:false }).unwrap();
    assert!(asm.contains("strb w9, [x19, #36]")); // iflag
    assert!(asm.contains("strb w9, [x19, #37]")); // irq_shadow
    assert!(asm.contains("strb w9, [x19, #29]")); // cf
}
