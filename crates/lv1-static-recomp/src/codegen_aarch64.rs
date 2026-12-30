use crate::ir::{IrOp, IrProgram};
use std::fmt::Write;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodegenError { pub reason: String }
impl std::fmt::Display for CodegenError { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "aarch64 codegen error: {}", self.reason) } }
impl std::error::Error for CodegenError {}

pub struct AArch64Options { pub function_name: String, pub entry_offset: u16 }
impl Default for AArch64Options { fn default() -> Self { Self { function_name: "candidate_a".into(), entry_offset: 0x2352 } } }

// AOT AArch64 (ARM64) assembly text for Candidate A subset.
// ABI (simplified, documented): x0 = pointer to guest mem (u8*), x1 = pointer to GuestState (C layout).
// Guest AX in w2, ZF/SF/PF/CF/OF in w3..w7 as needed. This is an AOT translation artifact, not a runtime x86 emulator.
pub fn generate_aarch64(program: &IrProgram, opts: &AArch64Options) -> Result<String, CodegenError> {
    for ins in &program.instrs {
        if let IrOp::CallRel16 { target_offset, .. } = ins.op {
            return Err(CodegenError{reason: format!("unsupported CALL rel16 to 0x{target_offset:04X} at source 0x{:04X}", ins.source_offset)});
        }
    }
    let mut out = String::new();
    out.push_str("// AOT-generated AArch64 assembly for LV1 Candidate A subset\n");
    out.push_str("// ABI: x0=guest_mem_base, x1=guest_state_ptr (GuestState C layout)\n");
    out.push_str("// No runtime x86 interpreter. Unsupported paths fail-fast at codegen time.\n");
    let _ = writeln!(out, ".global {}", opts.function_name);
    let _ = writeln!(out, "{}:", opts.function_name);
    out.push_str("    // prologue (minimal)\n");
    out.push_str("    stp x29, x30, [sp, #-16]!\n");
    out.push_str("    mov x29, sp\n");
    out.push_str("    // load AX from state (offset 0)\n");
    out.push_str("    ldrh w2, [x1, #0]\n");
    let _ = writeln!(out, "    b .Lloc_{:04X}", opts.entry_offset);

    for ins in &program.instrs {
        let _ = writeln!(out, ".Lloc_{:04X}:", ins.source_offset);
        let _ = writeln!(out, "    // source 0x{:04X}", ins.source_offset);
        let _ = writeln!(out, "    mov w9, #0x{:04X}", ins.source_offset);
        out.push_str("    strh w9, [x1, #2]        // ip\n");
        match &ins.op {
            IrOp::MovAxImm16(imm) => { let _ = writeln!(out, "    mov w2, #0x{:04X}", imm); }
            IrOp::LoadAxMem16 { addr } => {
                let _ = writeln!(out, "    mov w10, #0x{:04X}", addr);
                out.push_str("    ldrh w2, [x0, x10]\n");
            }
            IrOp::StoreAxMem16 { addr } => {
                let _ = writeln!(out, "    mov w10, #0x{:04X}", addr);
                out.push_str("    strh w2, [x0, x10]\n");
            }
            IrOp::TestMemImm16 { addr, imm } => {
                let _ = writeln!(out, "    mov w10, #0x{:04X}", addr);
                out.push_str("    ldrh w11, [x0, x10]\n");
                let _ = writeln!(out, "    mov w12, #0x{:04X}", imm);
                out.push_str("    and w11, w11, w12\n");
                out.push_str("    // set flags (ZF/SF/PF/CF/OF) in state\n");
                out.push_str("    cmp w11, #0\n");
                out.push_str("    cset w3, eq          // ZF\n");
                out.push_str("    ubfx w4, w11, #15, #1 // SF\n");
                out.push_str("    // PF: compute low-byte parity\n");
                out.push_str("    and w12, w11, #0xFF\n");
                out.push_str("    eor w12, w12, w12, lsr #4\n");
                out.push_str("    eor w12, w12, w12, lsr #2\n");
                out.push_str("    eor w12, w12, w12, lsr #1\n");
                out.push_str("    mvn w12, w12\n");
                out.push_str("    and w5, w12, #1      // PF\n");
                out.push_str("    mov w6, #0           // CF\n");
                out.push_str("    mov w7, #0           // OF\n");
                out.push_str("    strb w3, [x1, #8]\n");
                out.push_str("    strb w4, [x1, #9]\n");
                out.push_str("    strb w5, [x1, #10]\n");
                out.push_str("    strb w6, [x1, #11]\n");
                out.push_str("    strb w7, [x1, #12]\n");
            }
            IrOp::OrAxMem16 { addr } => {
                let _ = writeln!(out, "    mov w10, #0x{:04X}", addr);
                out.push_str("    ldrh w11, [x0, x10]\n");
                out.push_str("    orr w2, w2, w11\n");
                out.push_str("    uxth w2, w2\n");
                out.push_str("    cmp w2, #0\n");
                out.push_str("    cset w3, eq\n");
                out.push_str("    ubfx w4, w2, #15, #1\n");
                out.push_str("    and w12, w2, #0xFF\n");
                out.push_str("    eor w12, w12, w12, lsr #4\n");
                out.push_str("    eor w12, w12, w12, lsr #2\n");
                out.push_str("    eor w12, w12, w12, lsr #1\n");
                out.push_str("    mvn w12, w12\n");
                out.push_str("    and w5, w12, #1\n");
                out.push_str("    mov w6, #0\n");
                out.push_str("    mov w7, #0\n");
                out.push_str("    strb w3, [x1, #8]\n strb w4, [x1, #9]\n strb w5, [x1, #10]\n strb w6, [x1, #11]\n strb w7, [x1, #12]\n");
            }
            IrOp::XorAxMem16 { addr } => {
                let _ = writeln!(out, "    mov w10, #0x{:04X}", addr);
                out.push_str("    ldrh w11, [x0, x10]\n");
                out.push_str("    eor w2, w2, w11\n");
                out.push_str("    uxth w2, w2\n");
                out.push_str("    cmp w2, #0\n");
                out.push_str("    cset w3, eq\n");
                out.push_str("    ubfx w4, w2, #15, #1\n");
                out.push_str("    and w12, w2, #0xFF\n");
                out.push_str("    eor w12, w12, w12, lsr #4\n");
                out.push_str("    eor w12, w12, w12, lsr #2\n");
                out.push_str("    eor w12, w12, w12, lsr #1\n");
                out.push_str("    mvn w12, w12\n");
                out.push_str("    and w5, w12, #1\n");
                out.push_str("    mov w6, #0\n");
                out.push_str("    mov w7, #0\n");
                out.push_str("    strb w3, [x1, #8]\n strb w4, [x1, #9]\n strb w5, [x1, #10]\n strb w6, [x1, #11]\n strb w7, [x1, #12]\n");
            }
            IrOp::AndAxMem16 { addr } => {
                let _ = writeln!(out, "    mov w10, #0x{:04X}", addr);
                out.push_str("    ldrh w11, [x0, x10]\n");
                out.push_str("    and w2, w2, w11\n");
                out.push_str("    uxth w2, w2\n");
                out.push_str("    cmp w2, #0\n");
                out.push_str("    cset w3, eq\n");
                out.push_str("    ubfx w4, w2, #15, #1\n");
                out.push_str("    and w12, w2, #0xFF\n");
                out.push_str("    eor w12, w12, w12, lsr #4\n");
                out.push_str("    eor w12, w12, w12, lsr #2\n");
                out.push_str("    eor w12, w12, w12, lsr #1\n");
                out.push_str("    mvn w12, w12\n");
                out.push_str("    and w5, w12, #1\n");
                out.push_str("    mov w6, #0\n");
                out.push_str("    mov w7, #0\n");
                out.push_str("    strb w3, [x1, #8]\n strb w4, [x1, #9]\n strb w5, [x1, #10]\n strb w6, [x1, #11]\n strb w7, [x1, #12]\n");
            }
            IrOp::Jz { target_offset, fallthrough_offset } => {
                out.push_str("    ldrb w3, [x1, #8]    // reload ZF\n");
                let _ = writeln!(out, "    cbnz w3, .Lloc_{:04X}", target_offset);
                let _ = writeln!(out, "    b .Lloc_{:04X}", fallthrough_offset);
                continue;
            }
            IrOp::CallRel16 { .. } => { return Err(CodegenError{reason:"CALL should have been rejected".into()}); }
            IrOp::RetNear => {
                out.push_str("    // RET near: pop return IP from guest stack (SS:SP modeled as mem[sp])\n");
                out.push_str("    ldrh w10, [x1, #4]   // sp\n");
                out.push_str("    ldrh w11, [x0, x10]  // ret ip\n");
                out.push_str("    add w10, w10, #2\n");
                out.push_str("    strh w10, [x1, #4]\n");
                out.push_str("    strh w11, [x1, #2]   // ip = ret\n");
                out.push_str("    strh w2, [x1, #0]    // ax\n");
                out.push_str("    mov w12, #1\n");
                out.push_str("    strb w12, [x1, #14]  // halted\n");
                out.push_str("    mov w12, #0\n");
                out.push_str("    strh w12, [x1, #16]  // error_code\n");
                out.push_str("    ldp x29, x30, [sp], #16\n");
                out.push_str("    ret\n");
                continue;
            }
        }
        let next = ins.source_offset.wrapping_add(ins.source_len);
        let _ = writeln!(out, "    b .Lloc_{:04X}", next);
    }
    let end = program.instrs.last().map(|i| i.source_offset.wrapping_add(i.source_len)).unwrap_or(opts.entry_offset);
    let _ = writeln!(out, ".Lloc_{:04X}:", end);
    out.push_str("    strh w2, [x1, #0]\n");
    out.push_str("    mov w12, #1\n    strb w12, [x1, #14]\n    mov w12, #2\n    strh w12, [x1, #16]\n");
    out.push_str("    ldp x29, x30, [sp], #16\n    ret\n");
    Ok(out)
}
