use crate::ir::{IrOp, IrProgram};
use std::fmt::Write;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodegenError { pub reason: String }
impl std::fmt::Display for CodegenError { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "aarch64 codegen error: {}", self.reason) } }
impl std::error::Error for CodegenError {}

pub struct AArch64Options { pub function_name: String, pub entry_offset: u16, pub allow_call_failfast_stub: bool }
impl Default for AArch64Options { fn default() -> Self { Self { function_name: "candidate_a".into(), entry_offset: 0x2352, allow_call_failfast_stub: false } } }

// GuestState layout (must match runtime/guest_rt.h)
const OFF_AX: u32 = 0;
const OFF_SP: u32 = 14;
const OFF_IP: u32 = 16;
const OFF_DS: u32 = 20;
const OFF_SS: u32 = 24;
const OFF_ZF: u32 = 26;
const OFF_SF: u32 = 27;
const OFF_PF: u32 = 28;
const OFF_CF: u32 = 29;
const OFF_OF: u32 = 30;
const OFF_AF_DEFINED: u32 = 32;
const OFF_HALTED: u32 = 33;
const OFF_ERROR_CODE: u32 = 34;

fn emit_load_ax(out: &mut String) { let _ = writeln!(out, "    ldrh w2, [x0, #{}]", OFF_AX); }
fn emit_store_ax(out: &mut String) { let _ = writeln!(out, "    strh w2, [x0, #{}]", OFF_AX); }
fn emit_store_ip(out: &mut String, ip: u16) {
    let _ = writeln!(out, "    mov w9, #0x{:04X}", ip);
    let _ = writeln!(out, "    strh w9, [x0, #{}]", OFF_IP);
}
fn emit_fail(out: &mut String, code: u16) {
    emit_store_ax(out);
    let _ = writeln!(out, "    mov w9, #1");
    let _ = writeln!(out, "    strb w9, [x0, #{}]", OFF_HALTED);
    let _ = writeln!(out, "    mov w9, #{}", code);
    let _ = writeln!(out, "    strh w9, [x0, #{}]", OFF_ERROR_CODE);
    out.push_str("    b .Lret\n");
}

fn emit_set_flags_from_w11(out: &mut String) {
    out.push_str("    cmp w11, #0\n");
    out.push_str("    cset w3, eq\n");
    out.push_str("    ubfx w4, w11, #15, #1\n");
    out.push_str("    and w12, w11, #0xFF\n");
    out.push_str("    eor w12, w12, w12, lsr #4\n");
    out.push_str("    eor w12, w12, w12, lsr #2\n");
    out.push_str("    eor w12, w12, w12, lsr #1\n");
    out.push_str("    mvn w12, w12\n");
    out.push_str("    and w5, w12, #1\n");
    out.push_str("    mov w6, #0\n");
    out.push_str("    mov w7, #0\n");
    let _ = writeln!(out, "    strb w3, [x0, #{}]", OFF_ZF);
    let _ = writeln!(out, "    strb w4, [x0, #{}]", OFF_SF);
    let _ = writeln!(out, "    strb w5, [x0, #{}]", OFF_PF);
    let _ = writeln!(out, "    strb w6, [x0, #{}]", OFF_CF);
    let _ = writeln!(out, "    strb w7, [x0, #{}]", OFF_OF);
    let _ = writeln!(out, "    mov w9, #0");
    let _ = writeln!(out, "    strb w9, [x0, #{}]", OFF_AF_DEFINED);
}

// Reads 16-bit word from DS:addr into w11. Clobbers w9,w10,w12,w13,w14. On error branches to fail.
// Bytewise real-mode access: offset wraps at 16 bits and each physical byte wraps at 20 bits.
fn emit_read16_ds(out: &mut String, addr: u16) {
    let next = addr.wrapping_add(1);
    let _ = writeln!(out, "    ldrh w9, [x0, #{}]      // ds", OFF_DS);
    let _ = writeln!(out, "    mov w10, #0x{:04X}", addr);
    out.push_str("    add w12, w10, w9, lsl #4\n    and w12, w12, #0xFFFFF\n    cmp x12, x2\n    b.hs .Lmem_fault\n");
    out.push_str("    add x14, x1, x12\n    ldrb w11, [x14]\n");
    let _ = writeln!(out, "    mov w10, #0x{:04X}", next);
    out.push_str("    add w13, w10, w9, lsl #4\n    and w13, w13, #0xFFFFF\n    cmp x13, x2\n    b.hs .Lmem_fault\n");
    out.push_str("    add x14, x1, x13\n    ldrb w12, [x14]\n    orr w11, w11, w12, lsl #8\n");
}
fn emit_write16_ds(out: &mut String, addr: u16) {
    let next = addr.wrapping_add(1);
    let _ = writeln!(out, "    ldrh w9, [x0, #{}]      // ds", OFF_DS);
    let _ = writeln!(out, "    mov w10, #0x{:04X}", addr);
    out.push_str("    add w12, w10, w9, lsl #4\n    and w12, w12, #0xFFFFF\n    cmp x12, x2\n    b.hs .Lmem_fault\n");
    let _ = writeln!(out, "    mov w10, #0x{:04X}", next);
    out.push_str("    add w13, w10, w9, lsl #4\n    and w13, w13, #0xFFFFF\n    cmp x13, x2\n    b.hs .Lmem_fault\n");
    out.push_str("    add x14, x1, x12\n    strb w2, [x14]\n    lsr w11, w2, #8\n    add x14, x1, x13\n    strb w11, [x14]\n");
}

pub fn generate_aarch64(program: &IrProgram, opts: &AArch64Options) -> Result<String, CodegenError> {
    for ins in &program.instrs {
        if let IrOp::CallRel16 { target_offset, .. } = ins.op {
            if !opts.allow_call_failfast_stub {
                return Err(CodegenError{reason: format!("unsupported CALL rel16 to 0x{target_offset:04X} at source 0x{:04X} (callee contract unresolved). Use allow_call_failfast_stub only for explicit blocked-path harness.", ins.source_offset)});
            }
        }
    }
    let mut out = String::new();
    out.push_str("// AOT-generated AArch64 assembly for LV1 Candidate A subset\n");
    out.push_str("// ABI: x0=GuestState*, x1=guest_mem(u8*), x2=guest_mem_len\n");
    out.push_str("// Memory access: real-mode 20-bit physical ((seg<<4)+offset)&0xFFFFF, offset wraps 16-bit per byte (helper-compatible).\n");
    out.push_str("// No runtime x86 interpreter. Unsupported paths fail-fast at codegen time.\n");
    let _ = writeln!(out, ".global {}", opts.function_name);
    let _ = writeln!(out, "{}:", opts.function_name);
    out.push_str("    stp x29, x30, [sp, #-16]!\n");
    out.push_str("    mov x29, sp\n");
    out.push_str("    cbz x0, .Lnull_state\n    cbz x1, .Lbad_args\n");
    out.push_str("    movz x9, #0x10, lsl #16 // GUEST_MEM_MIN_SIZE = 1 MiB\n    cmp x2, x9\n    b.lo .Lbad_args\n");
    emit_load_ax(&mut out);
    let _ = writeln!(out, "    b .Lloc_{:04X}", opts.entry_offset);

    for ins in &program.instrs {
        let _ = writeln!(out, ".Lloc_{:04X}:", ins.source_offset);
        emit_store_ip(&mut out, ins.source_offset);
        match &ins.op {
            IrOp::MovAxImm16(imm) => { let _ = writeln!(out, "    mov w2, #0x{:04X}", imm); }
            IrOp::LoadAxMem16 { addr } => {
                emit_read16_ds(&mut out, *addr);
                out.push_str("    mov w2, w11\n");
            }
            IrOp::StoreAxMem16 { addr } => {
                emit_write16_ds(&mut out, *addr);
            }
            IrOp::TestMemImm16 { addr, imm } => {
                emit_read16_ds(&mut out, *addr);
                let _ = writeln!(out, "    mov w12, #0x{:04X}", imm);
                out.push_str("    and w11, w11, w12\n");
                emit_set_flags_from_w11(&mut out);
            }
            IrOp::OrAxMem16 { addr } => {
                emit_read16_ds(&mut out, *addr);
                out.push_str("    orr w2, w2, w11\n    uxth w2, w2\n    mov w11, w2\n");
                emit_set_flags_from_w11(&mut out);
            }
            IrOp::XorAxMem16 { addr } => {
                emit_read16_ds(&mut out, *addr);
                out.push_str("    eor w2, w2, w11\n    uxth w2, w2\n    mov w11, w2\n");
                emit_set_flags_from_w11(&mut out);
            }
            IrOp::AndAxMem16 { addr } => {
                emit_read16_ds(&mut out, *addr);
                out.push_str("    and w2, w2, w11\n    uxth w2, w2\n    mov w11, w2\n");
                emit_set_flags_from_w11(&mut out);
            }
            IrOp::Jz { target_offset, fallthrough_offset } => {
                let _ = writeln!(out, "    ldrb w3, [x0, #{}]    // ZF", OFF_ZF);
                let _ = writeln!(out, "    cbnz w3, .Lloc_{:04X}", target_offset);
                let _ = writeln!(out, "    b .Lloc_{:04X}", fallthrough_offset);
                continue;
            }
            IrOp::CallRel16 { target_offset, return_offset } => {
                if opts.allow_call_failfast_stub {
                    let _ = writeln!(out, "    // BLOCKED: unresolved CALL to 0x{target_offset:04X} (return 0x{return_offset:04X})");
                    emit_store_ax(&mut out);
                    out.push_str("    mov w9, #1\n");
                    let _ = writeln!(out, "    strb w9, [x0, #{}]", OFF_HALTED);
                    out.push_str("    mov w9, #1\n");
                    let _ = writeln!(out, "    strh w9, [x0, #{}]", OFF_ERROR_CODE);
                    out.push_str("    b .Lret\n");
                    continue;
                }
                return Err(CodegenError{reason:"CALL should have been rejected".into()});
            }
            IrOp::RetNear => {
                out.push_str("    // RET near: read return IP from SS:SP with real-mode wrapping\n");
                let _ = writeln!(out, "    ldrh w9, [x0, #{}]      // ss", OFF_SS);
                let _ = writeln!(out, "    ldrh w10, [x0, #{}]     // sp", OFF_SP);
                out.push_str("    add w12, w10, w9, lsl #4\n    and w12, w12, #0xFFFFF\n    cmp x12, x2\n    b.hs .Lmem_fault\n");
                out.push_str("    add w11, w10, #1\n    uxth w11, w11\n    add w13, w11, w9, lsl #4\n    and w13, w13, #0xFFFFF\n    cmp x13, x2\n    b.hs .Lmem_fault\n");
                out.push_str("    add x14, x1, x12\n    ldrb w11, [x14]\n    add x14, x1, x13\n    ldrb w12, [x14]\n    orr w11, w11, w12, lsl #8\n");
                out.push_str("    add w10, w10, #2\n    uxth w10, w10\n");
                let _ = writeln!(out, "    strh w10, [x0, #{}]", OFF_SP);
                let _ = writeln!(out, "    strh w11, [x0, #{}]", OFF_IP);
                emit_store_ax(&mut out);
                out.push_str("    mov w9, #1\n");
                let _ = writeln!(out, "    strb w9, [x0, #{}]", OFF_HALTED);
                out.push_str("    mov w9, #0\n");
                let _ = writeln!(out, "    strh w9, [x0, #{}]", OFF_ERROR_CODE);
                out.push_str("    b .Lret\n");
                continue;
            }
        }
        let next = ins.source_offset.wrapping_add(ins.source_len);
        let _ = writeln!(out, "    b .Lloc_{:04X}", next);

    }
    let end = program.instrs.last().map(|i| i.source_offset.wrapping_add(i.source_len)).unwrap_or(opts.entry_offset);
    let _ = writeln!(out, ".Lloc_{:04X}:", end);
    emit_store_ax(&mut out);
    out.push_str("    mov w9, #1\n");
    let _ = writeln!(out, "    strb w9, [x0, #{}]", OFF_HALTED);
    out.push_str("    mov w9, #2\n");
    let _ = writeln!(out, "    strh w9, [x0, #{}]", OFF_ERROR_CODE);
    out.push_str("    b .Lret\n");

    out.push_str(".Lmem_fault:\n");
    emit_fail(&mut out, 2);
    out.push_str(".Lbad_args:\n");
    out.push_str("    mov w9, #1\n");
    let _ = writeln!(out, "    strb w9, [x0, #{}]", OFF_HALTED);
    out.push_str("    mov w9, #2\n");
    let _ = writeln!(out, "    strh w9, [x0, #{}]", OFF_ERROR_CODE);
    out.push_str("    b .Lret\n");
    out.push_str(".Lnull_state:\n    b .Lret\n");
    out.push_str(".Lret:\n");
    out.push_str("    ldp x29, x30, [sp], #16\n");
    out.push_str("    ret\n");
    Ok(out)
}

