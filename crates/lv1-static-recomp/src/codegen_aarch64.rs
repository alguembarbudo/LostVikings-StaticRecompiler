use crate::ir::{IrOp, IrProgram};
use std::fmt::Write;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodegenError { pub reason: String }
impl std::fmt::Display for CodegenError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "aarch64 codegen error: {}", self.reason)
    }
}
impl std::error::Error for CodegenError {}

pub struct AArch64Options {
    pub function_name: String,
    pub entry_offset: u16,
    pub allow_call_failfast_stub: bool,
}
impl Default for AArch64Options {
    fn default() -> Self {
        Self {
            function_name: "candidate_a".into(),
            entry_offset: 0x2352,
            allow_call_failfast_stub: false,
        }
    }
}

// GuestState layout from runtime/guest_rt.h. Keep synchronized with that ABI.
const OFF_AX: u32 = 0;
#[allow(dead_code)]
const OFF_BX: u32 = 2;
const OFF_CX: u32 = 4;
#[allow(dead_code)]
const OFF_DX: u32 = 6;
#[allow(dead_code)]
const OFF_SI: u32 = 8;
#[allow(dead_code)]
const OFF_DI: u32 = 10;
#[allow(dead_code)]
const OFF_BP: u32 = 12;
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
const OFF_IFLAG: u32 = 36;
const OFF_IRQ_SHADOW: u32 = 37;
// io pointer is at offset 40 on AArch64 (padding after irq_shadow). df appended after io.
const OFF_DF: u32 = 48;

// AAPCS64 function-local register contract:
// x19 = GuestState*, x20 = guest memory base, x21 = guest_mem_len,
// w22 = translated guest AX. x19-x22 are callee-saved and restored.
fn emit_load_ax(out: &mut String) {
    let _ = writeln!(out, "    ldrh w22, [x19, #{}]", OFF_AX);
}
fn emit_store_ax(out: &mut String) {
    let _ = writeln!(out, "    strh w22, [x19, #{}]", OFF_AX);
}
fn emit_store_ip(out: &mut String, ip: u16) {
    let _ = writeln!(out, "    mov w9, #0x{ip:04X}");
    let _ = writeln!(out, "    strh w9, [x19, #{}]", OFF_IP);
}

fn emit_irq_retired(out: &mut String, label_id: u32) {
    let _ = writeln!(out, "    ldrb w9, [x19, #{}] // irq_shadow", OFF_IRQ_SHADOW);
    let _ = writeln!(out, "    cbz w9, .Lirq_done_{label_id}");
    out.push_str("    sub w9, w9, #1
");
    let _ = writeln!(out, "    strb w9, [x19, #{}]", OFF_IRQ_SHADOW);
    let _ = writeln!(out, ".Lirq_done_{label_id}:");
}
fn emit_fail(out: &mut String, code: u16) {
    emit_store_ax(out);
    out.push_str("    mov w9, #1\n");
    let _ = writeln!(out, "    strb w9, [x19, #{}]", OFF_HALTED);
    let _ = writeln!(out, "    mov w9, #{code}");
    let _ = writeln!(out, "    strh w9, [x19, #{}]", OFF_ERROR_CODE);
    out.push_str("    b .Lret\n");
}

// w11 is the 16-bit logical result. CF/OF become zero; AF is undefined.
fn emit_set_flags_from_w11(out: &mut String) {
    out.push_str("    uxth w11, w11\n");
    out.push_str("    cmp w11, #0\n    cset w3, eq\n");
    out.push_str("    ubfx w4, w11, #15, #1\n");
    out.push_str("    and w12, w11, #0xFF\n");
    out.push_str("    eor w12, w12, w12, lsr #4\n");
    out.push_str("    eor w12, w12, w12, lsr #2\n");
    out.push_str("    eor w12, w12, w12, lsr #1\n");
    out.push_str("    mvn w12, w12\n    and w5, w12, #1\n");
    out.push_str("    mov w6, #0\n    mov w7, #0\n    mov w9, #0\n");
    let _ = writeln!(out, "    strb w3, [x19, #{}]", OFF_ZF);
    let _ = writeln!(out, "    strb w4, [x19, #{}]", OFF_SF);
    let _ = writeln!(out, "    strb w5, [x19, #{}]", OFF_PF);
    let _ = writeln!(out, "    strb w6, [x19, #{}]", OFF_CF);
    let _ = writeln!(out, "    strb w7, [x19, #{}]", OFF_OF);
    let _ = writeln!(out, "    strb w9, [x19, #{}]", OFF_AF_DEFINED);
}

fn emit_read8_ds(out: &mut String, addr: u16) {
    let _ = writeln!(out, "    ldrh w9, [x19, #{}] // DS", OFF_DS);
    let _ = writeln!(out, "    mov w10, #0x{addr:04X}");
    out.push_str("    add w12, w10, w9, lsl #4\n    and w12, w12, #0xFFFFF\n");
    out.push_str("    cmp x12, x21\n    b.hs .Lmem_fault\n");
    out.push_str("    add x14, x20, x12\n    ldrb w11, [x14]\n");
}

// Bytewise real-mode access. The second byte uses (offset+1) modulo 2^16,
// then independently applies the 20-bit physical bus mask.
fn emit_read16_ds(out: &mut String, addr: u16) {
    let next = addr.wrapping_add(1);
    let _ = writeln!(out, "    ldrh w9, [x19, #{}] // DS", OFF_DS);
    let _ = writeln!(out, "    mov w10, #0x{addr:04X}");
    out.push_str("    add w12, w10, w9, lsl #4\n    and w12, w12, #0xFFFFF\n");
    out.push_str("    cmp x12, x21\n    b.hs .Lmem_fault\n");
    out.push_str("    add x14, x20, x12\n    ldrb w11, [x14]\n");
    let _ = writeln!(out, "    mov w10, #0x{next:04X}");
    out.push_str("    add w13, w10, w9, lsl #4\n    and w13, w13, #0xFFFFF\n");
    out.push_str("    cmp x13, x21\n    b.hs .Lmem_fault\n");
    out.push_str("    add x14, x20, x13\n    ldrb w12, [x14]\n");
    out.push_str("    orr w11, w11, w12, lsl #8\n");
}
fn emit_write16_ds(out: &mut String, addr: u16) {
    let next = addr.wrapping_add(1);
    let _ = writeln!(out, "    ldrh w9, [x19, #{}] // DS", OFF_DS);
    let _ = writeln!(out, "    mov w10, #0x{addr:04X}");
    out.push_str("    add w12, w10, w9, lsl #4\n    and w12, w12, #0xFFFFF\n");
    out.push_str("    cmp x12, x21\n    b.hs .Lmem_fault\n");
    let _ = writeln!(out, "    mov w10, #0x{next:04X}");
    out.push_str("    add w13, w10, w9, lsl #4\n    and w13, w13, #0xFFFFF\n");
    out.push_str("    cmp x13, x21\n    b.hs .Lmem_fault\n");
    out.push_str("    add x14, x20, x12\n    strb w22, [x14]\n");
    out.push_str("    lsr w11, w22, #8\n    add x14, x20, x13\n    strb w11, [x14]\n");
}

fn emit_write16_imm_ds(out: &mut String, addr: u16, imm: u16) {
    let next = addr.wrapping_add(1);
    let _ = writeln!(out, "    ldrh w9, [x19, #{}] // DS", OFF_DS);
    let _ = writeln!(out, "    mov w10, #0x{addr:04X}");
    out.push_str("    add w12, w10, w9, lsl #4\n    and w12, w12, #0xFFFFF\n");
    out.push_str("    cmp x12, x21\n    b.hs .Lmem_fault\n");
    let _ = writeln!(out, "    mov w10, #0x{next:04X}");
    out.push_str("    add w13, w10, w9, lsl #4\n    and w13, w13, #0xFFFFF\n");
    out.push_str("    cmp x13, x21\n    b.hs .Lmem_fault\n");
    let _ = writeln!(out, "    mov w11, #0x{imm:04X}");
    out.push_str("    add x14, x20, x12\n    strb w11, [x14]\n");
    out.push_str("    lsr w11, w11, #8\n    add x14, x20, x13\n    strb w11, [x14]\n");
}

fn emit_write8_imm_ds(out: &mut String, addr: u16, imm: u8) {
    let _ = writeln!(out, "    ldrh w9, [x19, #{}] // DS", OFF_DS);
    let _ = writeln!(out, "    mov w10, #0x{addr:04X}");
    out.push_str("    add w12, w10, w9, lsl #4\n    and w12, w12, #0xFFFFF\n");
    out.push_str("    cmp x12, x21\n    b.hs .Lmem_fault\n");
    let _ = writeln!(out, "    mov w11, #0x{imm:02X}");
    out.push_str("    add x14, x20, x12\n    strb w11, [x14]\n");
}

fn emit_ret_near(out: &mut String) {
    out.push_str("    // RET near: pop return IP from SS:SP.\n");
    let _ = writeln!(out, "    ldrh w9, [x19, #{}] // SS", OFF_SS);
    let _ = writeln!(out, "    ldrh w10, [x19, #{}] // SP", OFF_SP);
    out.push_str("    add w12, w10, w9, lsl #4\n    and w12, w12, #0xFFFFF\n");
    out.push_str("    cmp x12, x21\n    b.hs .Lmem_fault\n");
    out.push_str("    add w11, w10, #1\n    uxth w11, w11\n");
    out.push_str("    add w13, w11, w9, lsl #4\n    and w13, w13, #0xFFFFF\n");
    out.push_str("    cmp x13, x21\n    b.hs .Lmem_fault\n");
    out.push_str("    add x14, x20, x12\n    ldrb w11, [x14]\n");
    out.push_str("    add x14, x20, x13\n    ldrb w12, [x14]\n");
    out.push_str("    orr w11, w11, w12, lsl #8\n");
    out.push_str("    add w10, w10, #2\n    uxth w10, w10\n");
    let _ = writeln!(out, "    strh w10, [x19, #{}]", OFF_SP);
    let _ = writeln!(out, "    strh w11, [x19, #{}]", OFF_IP);
    emit_store_ax(out);
    out.push_str("    mov w9, #1\n");
    let _ = writeln!(out, "    strb w9, [x19, #{}]", OFF_HALTED);
    out.push_str("    mov w9, #0\n");
    let _ = writeln!(out, "    strh w9, [x19, #{}]", OFF_ERROR_CODE);
    out.push_str("    b .Lret\n");
}

pub fn generate_aarch64(program: &IrProgram, opts: &AArch64Options) -> Result<String, CodegenError> {
    let mut out = String::new();
    out.push_str("// AOT-generated AArch64 assembly; segmented real-mode guest ABI.\n");
    out.push_str("// ABI: x0=GuestState*, x1=guest_mem(u8*), x2=guest_mem_len.\n");
    out.push_str("// Internal: x19=GuestState*, x20=guest_mem, x21=guest_mem_len, w22=AX.\n");
    out.push_str("// Data uses DS:offset; RET near uses SS:SP; physical bus wraps at 20 bits.\n");
    out.push_str("// CALL rel16 emits stub (error code 1) when allow_call_failfast_stub is enabled.\n");
    let _ = writeln!(out, ".global {}", opts.function_name);
    let _ = writeln!(out, "{}:", opts.function_name);
    out.push_str("    stp x29, x30, [sp, #-16]!\n    mov x29, sp\n");
    out.push_str("    stp x19, x20, [sp, #-16]!\n    stp x21, x22, [sp, #-16]!\n");
    out.push_str("    cbz x0, .Lnull_state\n");
    out.push_str("    mov x19, x0\n    mov x20, x1\n    mov x21, x2\n");
    out.push_str("    cbz x20, .Lbad_args\n");
    out.push_str("    movz x9, #0x10, lsl #16 // GUEST_MEM_MIN_SIZE = 1 MiB\n");
    out.push_str("    cmp x21, x9\n    b.lo .Lbad_args\n");
    emit_load_ax(&mut out);
    let _ = writeln!(out, "    b .Lloc_{:04X}", opts.entry_offset);

    let mut irq_id: u32 = 0;
    for ins in &program.instrs {
        let _ = writeln!(out, ".Lloc_{:04X}:", ins.source_offset);
        emit_store_ip(&mut out, ins.source_offset);
        match &ins.op {
            IrOp::MovAxImm16(imm) => {
                let _ = writeln!(out, "    mov w22, #0x{imm:04X}");
            }
            IrOp::LoadAxMem16 { addr } => {
                emit_read16_ds(&mut out, *addr);
                out.push_str("    mov w22, w11\n");
            }
            IrOp::StoreAxMem16 { addr } => emit_write16_ds(&mut out, *addr),
            IrOp::MovRegImm16 { reg, imm } => {
                let off = match reg { crate::ir::Reg16::AX=>OFF_AX, crate::ir::Reg16::CX=>4, crate::ir::Reg16::DX=>6, crate::ir::Reg16::BX=>2, crate::ir::Reg16::SP=>OFF_SP, crate::ir::Reg16::BP=>12, crate::ir::Reg16::SI=>8, crate::ir::Reg16::DI=>10 };
                let _ = writeln!(out, "    mov w9, #0x{imm:04X}");
                if matches!(reg, crate::ir::Reg16::AX) { out.push_str("    mov w22, w9\n"); } else { let _ = writeln!(out, "    strh w9, [x19, #{off}]"); }
            }
            IrOp::LoadRegMem16 { reg, addr } => {
                emit_read16_ds(&mut out, *addr);
                let off = match reg { crate::ir::Reg16::AX=>OFF_AX, crate::ir::Reg16::CX=>4, crate::ir::Reg16::DX=>6, crate::ir::Reg16::BX=>2, crate::ir::Reg16::SP=>OFF_SP, crate::ir::Reg16::BP=>12, crate::ir::Reg16::SI=>8, crate::ir::Reg16::DI=>10 };
                if matches!(reg, crate::ir::Reg16::AX) { out.push_str("    mov w22, w11\n"); } else { let _ = writeln!(out, "    strh w11, [x19, #{off}]"); }
            }
            IrOp::StoreRegMem16 { addr, reg } => {
                let off = match reg { crate::ir::Reg16::AX=>OFF_AX, crate::ir::Reg16::CX=>4, crate::ir::Reg16::DX=>6, crate::ir::Reg16::BX=>2, crate::ir::Reg16::SP=>OFF_SP, crate::ir::Reg16::BP=>12, crate::ir::Reg16::SI=>8, crate::ir::Reg16::DI=>10 };
                if matches!(reg, crate::ir::Reg16::AX) { emit_write16_ds(&mut out, *addr); }
                else {
                    let _ = writeln!(out, "    ldrh w11, [x19, #{off}] // src reg");
                    // write w11 to mem[ds:addr] (reuse write sequence but with w11 as value)
                    let next = addr.wrapping_add(1);
                    let _ = writeln!(out, "    ldrh w9, [x19, #{}] // DS", OFF_DS);
                    let _ = writeln!(out, "    mov w10, #0x{addr:04X}");
                    out.push_str("    add w12, w10, w9, lsl #4\n    and w12, w12, #0xFFFFF\n");
                    out.push_str("    cmp x12, x21\n    b.hs .Lmem_fault\n");
                    let _ = writeln!(out, "    mov w10, #0x{next:04X}");
                    out.push_str("    add w13, w10, w9, lsl #4\n    and w13, w13, #0xFFFFF\n");
                    out.push_str("    cmp x13, x21\n    b.hs .Lmem_fault\n");
                    out.push_str("    add x14, x20, x12\n    strb w11, [x14]\n");
                    out.push_str("    lsr w15, w11, #8\n    add x14, x20, x13\n    strb w15, [x14]\n");
                }
            }
            IrOp::MovRegReg16 { dst, src } => {
                let off_s = match src { crate::ir::Reg16::AX=>OFF_AX, crate::ir::Reg16::CX=>4, crate::ir::Reg16::DX=>6, crate::ir::Reg16::BX=>2, crate::ir::Reg16::SP=>OFF_SP, crate::ir::Reg16::BP=>12, crate::ir::Reg16::SI=>8, crate::ir::Reg16::DI=>10 };
                let off_d = match dst { crate::ir::Reg16::AX=>OFF_AX, crate::ir::Reg16::CX=>4, crate::ir::Reg16::DX=>6, crate::ir::Reg16::BX=>2, crate::ir::Reg16::SP=>OFF_SP, crate::ir::Reg16::BP=>12, crate::ir::Reg16::SI=>8, crate::ir::Reg16::DI=>10 };
                if matches!(src, crate::ir::Reg16::AX) { out.push_str("    mov w9, w22\n"); } else { let _ = writeln!(out, "    ldrh w9, [x19, #{off_s}]"); }
                if matches!(dst, crate::ir::Reg16::AX) { out.push_str("    mov w22, w9\n"); } else { let _ = writeln!(out, "    strh w9, [x19, #{off_d}]"); }
            }
            IrOp::StoreImm16 { addr, imm } => emit_write16_imm_ds(&mut out, *addr, *imm),
            IrOp::StoreImm8 { addr, imm } => emit_write8_imm_ds(&mut out, *addr, *imm),
            IrOp::TestMemImm16 { addr, imm } => {
                emit_read16_ds(&mut out, *addr);
                let _ = writeln!(out, "    mov w12, #0x{imm:04X}");
                out.push_str("    and w11, w11, w12\n");
                emit_set_flags_from_w11(&mut out);
            }
            IrOp::OrAxMem16 { addr } | IrOp::XorAxMem16 { addr } | IrOp::AndAxMem16 { addr } => {
                emit_read16_ds(&mut out, *addr);
                match &ins.op {
                    IrOp::OrAxMem16 { .. } => out.push_str("    orr w22, w22, w11\n"),
                    IrOp::XorAxMem16 { .. } => out.push_str("    eor w22, w22, w11\n"),
                    IrOp::AndAxMem16 { .. } => out.push_str("    and w22, w22, w11\n"),
                    _ => unreachable!(),
                }
                out.push_str("    uxth w22, w22\n    mov w11, w22\n");
                emit_set_flags_from_w11(&mut out);
            }
            IrOp::Jz { target_offset, fallthrough_offset } => {
                let _ = writeln!(out, "    ldrb w10, [x19, #{}] // ZF", OFF_ZF);
                emit_irq_retired(&mut out, irq_id); irq_id += 1;
                let _ = writeln!(out, "    cbnz w10, .Lloc_{target_offset:04X}");
                let _ = writeln!(out, "    b .Lloc_{fallthrough_offset:04X}");
                continue;
            }
            IrOp::Jne { target_offset, fallthrough_offset } => {
                let _ = writeln!(out, "    ldrb w10, [x19, #{}] // ZF", OFF_ZF);
                emit_irq_retired(&mut out, irq_id); irq_id += 1;
                let _ = writeln!(out, "    cbz w10, .Lloc_{target_offset:04X}");
                let _ = writeln!(out, "    b .Lloc_{fallthrough_offset:04X}");
                continue;
            }
            IrOp::Jcxz { target_offset, fallthrough_offset } => {
                let _ = writeln!(out, "    ldrh w10, [x19, #{}] // CX", OFF_CX);
                emit_irq_retired(&mut out, irq_id); irq_id += 1;
                let _ = writeln!(out, "    cbz w10, .Lloc_{target_offset:04X}");
                let _ = writeln!(out, "    b .Lloc_{fallthrough_offset:04X}");
                continue;
            }
            IrOp::Loope { target_offset, fallthrough_offset } => {
                let _ = writeln!(out, "    ldrh w10, [x19, #{}] // CX", OFF_CX);
                out.push_str("    sub w10, w10, #1\n");
                out.push_str("    uxth w10, w10\n");
                let _ = writeln!(out, "    strh w10, [x19, #{}]", OFF_CX);
                emit_irq_retired(&mut out, irq_id); irq_id += 1;
                let _ = writeln!(out, "    cbz w10, .Lloc_{fallthrough_offset:04X}");
                let _ = writeln!(out, "    ldrb w11, [x19, #{}] // ZF", OFF_ZF);
                let _ = writeln!(out, "    cbnz w11, .Lloc_{target_offset:04X}");
                let _ = writeln!(out, "    b .Lloc_{fallthrough_offset:04X}");
                continue;
            }
            IrOp::Jmp { target_offset } => {
                emit_irq_retired(&mut out, irq_id); irq_id += 1;
                let _ = writeln!(out, "    b .Lloc_{target_offset:04X}");
                continue;
            }
            IrOp::TestAxImm16 { imm } => {
                let _ = writeln!(out, "    mov w12, #0x{imm:04X}");
                out.push_str("    and w11, w22, w12\n");
                emit_set_flags_from_w11(&mut out);
            }
            IrOp::CmpAxImm16 { imm } => {
                let _ = writeln!(out, "    mov w12, #0x{imm:04X}");
                out.push_str("    and w9, w22, #0xFFFF\n");
                out.push_str("    sub w11, w9, w12\n");
                out.push_str("    uxth w11, w11\n");
                // flags: ZF/SF/PF from result
                emit_set_flags_from_w11(&mut out);
                // CF = a < b
                out.push_str("    cmp w9, w12\n");
                out.push_str("    cset w10, lo\n");
                let _ = writeln!(out, "    strb w10, [x19, #{}]", OFF_CF);
                // OF for subtraction
                out.push_str("    eor w13, w9, w12\n");
                out.push_str("    eor w14, w9, w11\n");
                out.push_str("    and w13, w13, w14\n");
                out.push_str("    lsr w13, w13, #15\n");
                out.push_str("    and w13, w13, #1\n");
                let _ = writeln!(out, "    strb w13, [x19, #{}]", OFF_OF);
            }
            IrOp::CmpAlImm8 { imm } => {
                let _ = writeln!(out, "    mov w12, #0x{imm:02X}");
                out.push_str("    and w9, w22, #0xFF\n");
                out.push_str("    sub w11, w9, w12\n");
                out.push_str("    and w11, w11, #0xFF\n");
                // flags from 8-bit result
                let _ = writeln!(out, "    cmp w11, #0\n    cset w10, eq\n    strb w10, [x19, #{}]", OFF_ZF);
                out.push_str("    lsr w10, w11, #7\n");
                let _ = writeln!(out, "    strb w10, [x19, #{}]", OFF_SF);
                out.push_str("    eor w10, w11, w11, lsr #4\n    eor w10, w10, w10, lsr #2\n    eor w10, w10, w10, lsr #1\n    mvn w10, w10\n    and w10, w10, #1\n");
                let _ = writeln!(out, "    strb w10, [x19, #{}]", OFF_PF);
                out.push_str("    cmp w9, w12\n    cset w10, lo\n");
                let _ = writeln!(out, "    strb w10, [x19, #{}]", OFF_CF);
                out.push_str("    eor w13, w9, w12\n    eor w14, w9, w11\n    and w13, w13, w14\n    lsr w13, w13, #7\n    and w13, w13, #1\n");
                let _ = writeln!(out, "    strb w13, [x19, #{}]", OFF_OF);
            }
            IrOp::MovReg8Imm8 { reg, imm } => {
                let _ = writeln!(out, "    mov w9, #0x{imm:02X}");
                match reg { crate::ir::Reg8::AL => out.push_str("    bfi w22, w9, #0, #8\n"), crate::ir::Reg8::AH => out.push_str("    bfi w22, w9, #8, #8\n"), _ => { emit_fail(&mut out, 2); continue; } }
            }
            IrOp::NotReg16 { reg } => {
                let off = match reg { crate::ir::Reg16::AX=>0u32, crate::ir::Reg16::BX=>2, crate::ir::Reg16::CX=>4, crate::ir::Reg16::DX=>6, crate::ir::Reg16::SI=>8, crate::ir::Reg16::DI=>10, crate::ir::Reg16::BP=>12, crate::ir::Reg16::SP=>14 };
                if matches!(reg, crate::ir::Reg16::AX) { out.push_str("    mvn w22, w22\n    uxth w22, w22\n"); }
                else { let _ = writeln!(out, "    ldrh w9, [x19, #{}]", off); out.push_str("    mvn w9, w9\n    uxth w9, w9\n"); let _ = writeln!(out, "    strh w9, [x19, #{}]", off); }
            }
            IrOp::TestMem8Imm8 { addr, imm } => {
                emit_read8_ds(&mut out, *addr);
                let _ = writeln!(out, "    mov w12, #0x{imm:02X}");
                out.push_str("    and w11, w11, w12\n");
                // set flags from 8-bit result in w11
                let _ = writeln!(out, "    cmp w11, #0\n    cset w10, eq\n    strb w10, [x19, #{}]", OFF_ZF);
                out.push_str("    lsr w10, w11, #7\n");
                let _ = writeln!(out, "    strb w10, [x19, #{}]", OFF_SF);
                out.push_str("    eor w10, w11, w11, lsr #4\n    eor w10, w10, w10, lsr #2\n    eor w10, w10, w10, lsr #1\n    mvn w10, w10\n    and w10, w10, #1\n");
                let _ = writeln!(out, "    strb w10, [x19, #{}]", OFF_PF);
                out.push_str("    mov w10, #0\n");
                let _ = writeln!(out, "    strb w10, [x19, #{}]", OFF_CF);
                let _ = writeln!(out, "    strb w10, [x19, #{}]", OFF_OF);
            }
            IrOp::PushReg16 { .. } | IrOp::PopReg16 { .. } | IrOp::PushSeg { .. } | IrOp::PopSeg { .. } => {
                out.push_str("    // PUSH/POP not yet implemented in AArch64 asm emitter (C path supported)\n");
                emit_irq_retired(&mut out, irq_id); irq_id += 1;
                emit_fail(&mut out, 2);
                continue;
            }
            IrOp::MovSregToReg16 { .. } | IrOp::MovReg16ToSreg { .. } | IrOp::ShiftReg16Imm8 { .. } | IrOp::ShiftReg16Cl { .. } | IrOp::ShiftReg8Imm8 { .. } | IrOp::ShiftReg8Cl { .. } | IrOp::AluReg16Imm { .. } | IrOp::AluReg8Imm { .. }
            | IrOp::LoadReg16Ea { .. } | IrOp::StoreEaReg16 { .. } | IrOp::LoadReg8Ea { .. } | IrOp::StoreEaReg8 { .. } | IrOp::StoreEaImm16 { .. } | IrOp::StoreEaImm8 { .. } | IrOp::LoadAlMem16 { .. } | IrOp::StoreMem16Al { .. }
            | IrOp::TestEaReg8 { .. } | IrOp::TestReg16Reg16 { .. } | IrOp::TestEaReg16 { .. }
            | IrOp::TestEa16Imm16 { .. } | IrOp::TestEa8Imm8 { .. } | IrOp::NotEa16 { .. } | IrOp::NotEa8 { .. }
            | IrOp::IncReg16 { .. } | IrOp::DecReg16 { .. } | IrOp::IncReg8 { .. } | IrOp::DecReg8 { .. } | IrOp::IncEa16 { .. } | IrOp::DecEa16 { .. } | IrOp::IncEa8 { .. } | IrOp::DecEa8 { .. } | IrOp::PushEa16 { .. }
            | IrOp::AluReg16Reg16 { .. } | IrOp::AluEa16Reg16 { .. } | IrOp::AluReg16Ea16 { .. } | IrOp::AluAxImm16 { .. }
            | IrOp::AluReg8Reg8 { .. } | IrOp::AluEa8Reg8 { .. } | IrOp::AluReg8Ea8 { .. } | IrOp::AluAlImm8 { .. }
            | IrOp::IntImm8 { .. } | IrOp::CallFar { .. } | IrOp::CallFarConst { .. } | IrOp::RetFar | IrOp::Iret | IrOp::LeaReg16Ea { .. } | IrOp::Jcc { .. } | IrOp::StringOp { .. } | IrOp::Movs{..} | IrOp::Stos{..} | IrOp::Lods{..} | IrOp::Scas{..} | IrOp::Cmps{..} | IrOp::Les{..} | IrOp::Lds{..} | IrOp::ImulRegRegImm16{..} | IrOp::ImulRegEaImm16{..} | IrOp::ImulRegReg16{..} | IrOp::ImulRegEa16{..} | IrOp::Cbw | IrOp::Cwd | IrOp::MovsxReg16Rm8Reg{..} | IrOp::MovsxReg16Rm8Mem{..} | IrOp::MovsxReg16Rm16Reg{..} | IrOp::MovsxReg16Rm16Mem{..} | IrOp::XchgReg16Reg16{..} | IrOp::XchgEa16Reg16{..} | IrOp::Lahf | IrOp::Sahf | IrOp::Cmc | IrOp::Xlat | IrOp::Leave | IrOp::Pushf | IrOp::Popf | IrOp::Aam{..} | IrOp::Aad{..} | IrOp::Pusha | IrOp::Popa | IrOp::Wait | IrOp::Hlt | IrOp::Loopne{..} | IrOp::RetImm16{..} | IrOp::ShiftEa16Imm8{..} | IrOp::ShiftEa16Cl{..} | IrOp::ShiftEa8Imm8{..} | IrOp::ShiftEa8Cl{..} | IrOp::AluEa16Imm{..} | IrOp::AluEa8Imm{..} | IrOp::MovEa16ToSreg{..} | IrOp::MovSregToEa16{..} | IrOp::SegOverride { .. } => {
                out.push_str("    // SREG/SHIFT/ALU-imm/EA (C path supported) not yet implemented in AArch64 asm emitter\n");
                emit_irq_retired(&mut out, irq_id); irq_id += 1;
                emit_fail(&mut out, 2);
                continue;
            }
            IrOp::Nop => { /* no-op */ }
            IrOp::PushImm16{..} | IrOp::PushImm8{..} | IrOp::PopRm16Reg{..} | IrOp::PopRm16Mem{..} | IrOp::Loop{..}
            | IrOp::InAxDx | IrOp::OutDxAx | IrOp::InAlImm8{..} | IrOp::InAxImm8{..} | IrOp::OutImm8Al{..} | IrOp::OutImm8Ax{..}
            | IrOp::XchgReg8Reg8{..} | IrOp::XchgEa8Reg8{..}
            | IrOp::MovzxReg16Rm8Reg{..} | IrOp::MovzxReg16Rm8Mem{..} | IrOp::MovzxReg16Rm16Reg{..} | IrOp::MovzxReg16Rm16Mem{..}
            | IrOp::UnaryReg16{..} | IrOp::UnaryEa16{..} | IrOp::UnaryReg8{..} | IrOp::UnaryEa8{..}
            | IrOp::CallEa16{..} | IrOp::CallReg16{..} | IrOp::JmpEa16{..} | IrOp::JmpReg16{..}
            | IrOp::Unsupported { .. } => {
                out.push_str("    // unsupported op (C path supported/fail-closed)\n");
                emit_irq_retired(&mut out, irq_id); irq_id += 1;
                emit_fail(&mut out, 2);
                continue;
            }
            IrOp::CallRel16 { target_offset, return_offset } => {
                if !opts.allow_call_failfast_stub {
                    return Err(CodegenError {
                        reason: format!(
                            "unsupported CALL rel16 to 0x{target_offset:04X} at source 0x{:04X} (callee contract unresolved); enable only the explicit fail-fast harness stub to emit a blocked path",
                            ins.source_offset
                        ),
                    });
                }
                let _ = writeln!(out, "    // BLOCKED CALL: unresolved call to 0x{target_offset:04X} (return 0x{return_offset:04X})");
                emit_irq_retired(&mut out, irq_id); irq_id += 1;
                emit_fail(&mut out, 1);
                continue;
            }
            IrOp::RetNear => {
                emit_irq_retired(&mut out, irq_id); irq_id += 1;
                emit_ret_near(&mut out);
                continue;
            }
            IrOp::Cli => { let _ = writeln!(out, "    mov w9, #0\n    strb w9, [x19, #{}]", OFF_IFLAG); }
            IrOp::Sti => { let _ = writeln!(out, "    mov w9, #1\n    strb w9, [x19, #{}]", OFF_IFLAG); let _ = writeln!(out, "    mov w9, #2\n    strb w9, [x19, #{}]", OFF_IRQ_SHADOW); }
            IrOp::Cld => { let _ = writeln!(out, "    mov w9, #0\n    strb w9, [x19, #{}]", OFF_DF); }
            IrOp::Std => { let _ = writeln!(out, "    mov w9, #1\n    strb w9, [x19, #{}]", OFF_DF); }
            IrOp::Clc => { let _ = writeln!(out, "    mov w9, #0\n    strb w9, [x19, #{}]", OFF_CF); }
            IrOp::Stc => { let _ = writeln!(out, "    mov w9, #1\n    strb w9, [x19, #{}]", OFF_CF); }
            IrOp::MovReg8Reg8 { dst, src } => {
                // only AL/AH supported in AArch64 emitter for now
                match src { crate::ir::Reg8::AL => out.push_str("    and w9, w22, #0xFF\n"), crate::ir::Reg8::AH => out.push_str("    lsr w9, w22, #8\n"), _ => { emit_fail(&mut out, 2); continue; } }
                match dst { crate::ir::Reg8::AL => out.push_str("    bfi w22, w9, #0, #8\n"), crate::ir::Reg8::AH => out.push_str("    bfi w22, w9, #8, #8\n"), _ => { emit_fail(&mut out, 2); continue; } }
            }
            IrOp::TestAlImm8 { imm } => { let _ = writeln!(out, "    and w11, w22, #0xFF\n    mov w12, #0x{imm:02X}\n    and w11, w11, w12"); emit_set_flags_from_w11(&mut out); }
            IrOp::TestReg8Imm8 { reg, imm } => {
                match reg { crate::ir::Reg8::AL => out.push_str("    and w11, w22, #0xFF\n"), crate::ir::Reg8::AH => out.push_str("    lsr w11, w22, #8\n"), _ => { emit_fail(&mut out, 2); continue; } }
                let _ = writeln!(out, "    mov w12, #0x{imm:02X}\n    and w11, w11, w12");
                emit_set_flags_from_w11(&mut out);
            }
            IrOp::TestReg8Reg8 { dst, src } => {
                match dst { crate::ir::Reg8::AL => out.push_str("    and w11, w22, #0xFF\n"), crate::ir::Reg8::AH => out.push_str("    lsr w11, w22, #8\n"), _ => { emit_fail(&mut out, 2); continue; } }
                match src { crate::ir::Reg8::AL => out.push_str("    and w12, w22, #0xFF\n"), crate::ir::Reg8::AH => out.push_str("    lsr w12, w22, #8\n"), _ => { emit_fail(&mut out, 2); continue; } }
                out.push_str("    and w11, w11, w12\n");
                emit_set_flags_from_w11(&mut out);
            }
            IrOp::AndAlImm8 { imm } => {
                let _ = writeln!(out, "    and w9, w22, #0xFF\n    mov w12, #0x{imm:02X}\n    and w9, w9, w12\n    bfi w22, w9, #0, #8\n    mov w11, w9");
                emit_set_flags_from_w11(&mut out);
            }
            IrOp::XorReg8Imm8 { reg, imm } => {
                match reg { crate::ir::Reg8::AL => out.push_str("    and w9, w22, #0xFF\n"), crate::ir::Reg8::AH => out.push_str("    lsr w9, w22, #8\n"), _ => { emit_fail(&mut out, 2); continue; } }
                let _ = writeln!(out, "    mov w12, #0x{imm:02X}\n    eor w9, w9, w12\n    and w9, w9, #0xFF");
                match reg { crate::ir::Reg8::AL => out.push_str("    bfi w22, w9, #0, #8\n"), crate::ir::Reg8::AH => out.push_str("    bfi w22, w9, #8, #8\n"), _ => {} }
                out.push_str("    mov w11, w9\n");
                emit_set_flags_from_w11(&mut out);
            }
            IrOp::NotReg8 { reg } => {
                match reg { crate::ir::Reg8::AL => out.push_str("    and w9, w22, #0xFF\n    mvn w9, w9\n    and w9, w9, #0xFF\n    bfi w22, w9, #0, #8\n"), crate::ir::Reg8::AH => out.push_str("    lsr w9, w22, #8\n    mvn w9, w9\n    and w9, w9, #0xFF\n    bfi w22, w9, #8, #8\n"), _ => { emit_fail(&mut out, 2); continue; } }
            }
            IrOp::InAlDx => {
                out.push_str("    // IN AL,DX not yet implemented in AArch64 asm emitter (C path supported)\n");
                emit_irq_retired(&mut out, irq_id); irq_id += 1;
                emit_fail(&mut out, 2);
                continue;
            }
            IrOp::OutDxAl => {
                out.push_str("    // OUT DX,AL not yet implemented in AArch64 asm emitter (C path supported)\n");
                emit_irq_retired(&mut out, irq_id); irq_id += 1;
                emit_fail(&mut out, 2);
                continue;
            }
        }
        emit_irq_retired(&mut out, irq_id); irq_id += 1;
        let next = ins.source_offset.wrapping_add(ins.source_len);
        let _ = writeln!(out, "    b .Lloc_{next:04X}");
    }

    let end = program.instrs.last()
        .map(|i| i.source_offset.wrapping_add(i.source_len))
        .unwrap_or(opts.entry_offset);
    let last_falls_through = program.instrs.last().map(|i| {
        !matches!(i.op, IrOp::Jz{..} | IrOp::Jne{..} | IrOp::Jcxz{..} | IrOp::Loopne{..} | IrOp::Loope{..} | IrOp::Loop{..} | IrOp::Jmp{..} | IrOp::Jcc{..} | IrOp::CallRel16{..} | IrOp::RetNear | IrOp::RetImm16{..} | IrOp::IntImm8{..} | IrOp::CallFar{..} | IrOp::CallFarConst{..} | IrOp::RetFar | IrOp::Iret | IrOp::Wait | IrOp::Hlt | IrOp::StringOp{..} | IrOp::SegOverride{..} | IrOp::Unsupported{..} | IrOp::CallEa16{..} | IrOp::CallReg16{..} | IrOp::JmpEa16{..} | IrOp::JmpReg16{..})
    }).unwrap_or(true);
    if last_falls_through {
        let _ = writeln!(out, ".Lloc_{end:04X}:");
    }
    emit_fail(&mut out, 2);

    out.push_str(".Lio_fail_generic:\n");
    emit_store_ax(&mut out);
    out.push_str("    neg w9, w0\n");
    let _ = writeln!(out, "    strh w9, [x19, #{}]", OFF_ERROR_CODE);
    out.push_str("    mov w9, #1\n");
    let _ = writeln!(out, "    strb w9, [x19, #{}]", OFF_HALTED);
    out.push_str("    b .Lret\n");
    out.push_str(".Lmem_fault:\n");
    emit_fail(&mut out, 2);
    out.push_str(".Lbad_args:\n");
    out.push_str("    mov w9, #1\n");
    let _ = writeln!(out, "    strb w9, [x19, #{}]", OFF_HALTED);
    out.push_str("    mov w9, #2\n");
    let _ = writeln!(out, "    strh w9, [x19, #{}]", OFF_ERROR_CODE);
    out.push_str("    b .Lret\n");
    out.push_str(".Lnull_state:\n");
    out.push_str("    // Cannot report an error without GuestState.\n");
    out.push_str(".Lret:\n");
    out.push_str("    ldp x21, x22, [sp], #16\n");
    out.push_str("    ldp x19, x20, [sp], #16\n");
    out.push_str("    ldp x29, x30, [sp], #16\n");
    out.push_str("    ret\n");
    Ok(out)
}
