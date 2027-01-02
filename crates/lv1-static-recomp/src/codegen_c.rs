use crate::ir::{IrOp, IrProgram};
use std::fmt::Write;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodegenError { pub reason: String }
impl std::fmt::Display for CodegenError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "codegen error: {}", self.reason)
    }
}
impl std::error::Error for CodegenError {}

pub struct CodegenOptions {
    pub function_name: String,
    pub entry_offset: u16,
    pub allow_call_failfast_stub: bool,
    /// Emit real CALL/RET using guest stack + dispatch (for whole-graph recompilation).
    pub emit_real_calls: bool,
}
impl Default for CodegenOptions {
    fn default() -> Self {
        Self { function_name: "candidate_a".into(), entry_offset: 0x2352, allow_call_failfast_stub: false, emit_real_calls: false }
    }
}

fn emit_mem_read(out: &mut String, addr: u16, target: &str) {
    let _ = writeln!(out,
        "    if (!guest_read16(mem, mem_len, s->ds, 0x{addr:04X}, &{target})) {{ s->halted=1; s->error_code=2; s->ax=ax; return; }}");
}
fn emit_mem_write(out: &mut String, addr: u16, value: &str) {
    let _ = writeln!(out,
        "    if (!guest_write16(mem, mem_len, s->ds, 0x{addr:04X}, {value})) {{ s->halted=1; s->error_code=2; s->ax=ax; return; }}");
}
fn emit_mem_write8(out: &mut String, addr: u16, value: &str) {
    let _ = writeln!(out,
        "    if (!guest_write8(mem, mem_len, s->ds, 0x{addr:04X}, {value})) {{ s->halted=1; s->error_code=2; s->ax=ax; return; }}");
}


fn ea_expr(ea: &crate::ir::Ea) -> String {
    match ea {
        crate::ir::Ea::BxSi => "(uint16_t)(s->bx + s->si)".to_string(),
        crate::ir::Ea::BxDi => "(uint16_t)(s->bx + s->di)".to_string(),
        crate::ir::Ea::BpSi => "(uint16_t)(s->bp + s->si)".to_string(),
        crate::ir::Ea::BpDi => "(uint16_t)(s->bp + s->di)".to_string(),
        crate::ir::Ea::Si => "s->si".to_string(),
        crate::ir::Ea::Di => "s->di".to_string(),
        crate::ir::Ea::Disp16(a) => format!("0x{a:04X}u"),
        crate::ir::Ea::Bx => "s->bx".to_string(),
        crate::ir::Ea::Bp => "s->bp".to_string(),
        crate::ir::Ea::BxSiDisp(d) => format!("(uint16_t)((int32_t)s->bx + (int32_t)s->si + ({d}))"),
        crate::ir::Ea::BxDiDisp(d) => format!("(uint16_t)((int32_t)s->bx + (int32_t)s->di + ({d}))"),
        crate::ir::Ea::BpSiDisp(d) => format!("(uint16_t)((int32_t)s->bp + (int32_t)s->si + ({d}))"),
        crate::ir::Ea::BpDiDisp(d) => format!("(uint16_t)((int32_t)s->bp + (int32_t)s->di + ({d}))"),
        crate::ir::Ea::SiDisp(d) => format!("(uint16_t)((int32_t)s->si + ({d}))"),
        crate::ir::Ea::DiDisp(d) => format!("(uint16_t)((int32_t)s->di + ({d}))"),
        crate::ir::Ea::BpDisp(d) => format!("(uint16_t)((int32_t)s->bp + ({d}))"),
        crate::ir::Ea::BxDisp(d) => format!("(uint16_t)((int32_t)s->bx + ({d}))"),
    }
}
fn ea_seg(ea: &crate::ir::Ea) -> &'static str {
    // Uses segment override if active (consumes it). BP-based EAs default to SS unless overridden.
    match ea {
        crate::ir::Ea::BpSi|crate::ir::Ea::BpDi|crate::ir::Ea::BpDisp(_)|crate::ir::Ea::Bp|crate::ir::Ea::BpSiDisp(_)|crate::ir::Ea::BpDiDisp(_) => "(s->seg_ovr_active ? (s->seg_ovr_active=0, s->seg_ovr) : s->ss)",
        _ => "(s->seg_ovr_active ? (s->seg_ovr_active=0, s->seg_ovr) : s->ds)",
    }
}
pub fn generate_c(program: &IrProgram, opts: &CodegenOptions) -> Result<String, CodegenError> {
    for ins in &program.instrs {
        if let IrOp::CallRel16 { target_offset, .. } = ins.op {
            if !opts.allow_call_failfast_stub && !opts.emit_real_calls {
                return Err(CodegenError { reason: format!(
                    "unsupported CALL rel16 to 0x{target_offset:04X} at source 0x{:04X} (callee contract unresolved). Use allow_call_failfast_stub only for explicit blocked-path harness.",
                    ins.source_offset
                )});
            }
        }
    }

    let mut out = String::new();
    out.push_str("// AOT-generated C for LV1 Candidate A; memory uses real-mode DS:offset.\n");
    out.push_str("// GuestState layout and segmented memory helpers come from runtime/guest_rt.h.\n");
    out.push_str("#include <stdint.h>\n#include <stddef.h>\n#include \"guest_rt.h\"\n#include \"guest_irq.h\"\n#include \"guest_io.h\"\n#include \"guest_port.h\"\n#include \"guest_int.h\"\n\n");
    let _ = writeln!(out, "void {}(GuestState* s, uint8_t* mem, size_t mem_len) {{", opts.function_name);
    out.push_str("    if (!s || !mem || mem_len < GUEST_MEM_MIN_SIZE) { if (s) { s->halted=1; s->error_code=2; } return; }\n");
    out.push_str("    uint16_t ax = s->ax;\n");
    if opts.emit_real_calls { out.push_str("    uint32_t pc = 0;\n"); }
    let _ = writeln!(out, "    goto loc_{:04X};", opts.entry_offset);

    for ins in &program.instrs {
        let _ = writeln!(out, "loc_{:04X}:", ins.source_offset);
        let _ = writeln!(out, "    s->ip = 0x{:04X};", ins.source_offset);
        let (effective_op, _was_seg_override) = match &ins.op {
            IrOp::SegOverride { seg, inner } => {
                let sv = match *seg { 0x26=>"s->es", 0x2E=>"s->cs", 0x36=>"s->ss", 0x3E=>"s->ds", 0x64=>"s->fs", 0x65=>"s->gs", _=>"" };
                if sv.is_empty() {
                    let _ = writeln!(out, "    // unsupported segment override 0x{seg:02X}");
                    out.push_str("    s->ax=ax; s->halted=1; s->error_code=0x0026; return;\n");
                    continue;
                }
                let _ = writeln!(out, "    s->seg_ovr = {sv}; s->seg_ovr_active = 1; /* segment override */");
                (inner.as_ref(), true)
            }
            other => (other, false),
        };
        match effective_op {
            IrOp::MovAxImm16(imm) => { let _ = writeln!(out, "    ax = 0x{imm:04X};"); }
            IrOp::LoadAxMem16 { addr } => { emit_mem_read(&mut out, *addr, "ax"); }
            IrOp::StoreAxMem16 { addr } => { emit_mem_write(&mut out, *addr, "ax"); }
            IrOp::MovRegImm16 { reg, imm } => {
                let r = match reg { crate::ir::Reg16::AX=>"ax", crate::ir::Reg16::CX=>"s->cx", crate::ir::Reg16::DX=>"s->dx", crate::ir::Reg16::BX=>"s->bx", crate::ir::Reg16::SP=>"s->sp", crate::ir::Reg16::BP=>"s->bp", crate::ir::Reg16::SI=>"s->si", crate::ir::Reg16::DI=>"s->di" };
                let _ = writeln!(out, "    {r} = 0x{imm:04X}u;");
            }
            IrOp::LoadRegMem16 { reg, addr } => {
                let r = match reg { crate::ir::Reg16::AX=>"ax", crate::ir::Reg16::CX=>"s->cx", crate::ir::Reg16::DX=>"s->dx", crate::ir::Reg16::BX=>"s->bx", crate::ir::Reg16::SP=>"s->sp", crate::ir::Reg16::BP=>"s->bp", crate::ir::Reg16::SI=>"s->si", crate::ir::Reg16::DI=>"s->di" };
                out.push_str("    { uint16_t value=0; ");
                let _ = write!(out, "if (!guest_read16(mem, mem_len, s->ds, 0x{addr:04X}, &value)) {{ s->halted=1; s->error_code=2; s->ax=ax; return; }} ");
                let _ = writeln!(out, "{r}=value; }}");
            }
            IrOp::StoreRegMem16 { addr, reg } => {
                let r = match reg { crate::ir::Reg16::AX=>"ax", crate::ir::Reg16::CX=>"s->cx", crate::ir::Reg16::DX=>"s->dx", crate::ir::Reg16::BX=>"s->bx", crate::ir::Reg16::SP=>"s->sp", crate::ir::Reg16::BP=>"s->bp", crate::ir::Reg16::SI=>"s->si", crate::ir::Reg16::DI=>"s->di" };
                emit_mem_write(&mut out, *addr, r);
            }
            IrOp::MovRegReg16 { dst, src } => {
                let d = match dst { crate::ir::Reg16::AX=>"ax", crate::ir::Reg16::CX=>"s->cx", crate::ir::Reg16::DX=>"s->dx", crate::ir::Reg16::BX=>"s->bx", crate::ir::Reg16::SP=>"s->sp", crate::ir::Reg16::BP=>"s->bp", crate::ir::Reg16::SI=>"s->si", crate::ir::Reg16::DI=>"s->di" };
                let sr = match src { crate::ir::Reg16::AX=>"ax", crate::ir::Reg16::CX=>"s->cx", crate::ir::Reg16::DX=>"s->dx", crate::ir::Reg16::BX=>"s->bx", crate::ir::Reg16::SP=>"s->sp", crate::ir::Reg16::BP=>"s->bp", crate::ir::Reg16::SI=>"s->si", crate::ir::Reg16::DI=>"s->di" };
                let _ = writeln!(out, "    {d} = {sr};");
            }
            IrOp::StoreImm16 { addr, imm } => { emit_mem_write(&mut out, *addr, &format!("0x{imm:04X}u")); }
            IrOp::StoreImm8 { addr, imm } => { emit_mem_write8(&mut out, *addr, &format!("0x{imm:02X}u")); }
            IrOp::TestMemImm16 { addr, imm } => {
                out.push_str("    { uint16_t value;\n");
                emit_mem_read(&mut out, *addr, "value");
                let _ = writeln!(out, "      uint16_t tmp = (uint16_t)(value & 0x{imm:04X});");
                out.push_str("      s->zf=(tmp==0); s->sf=(uint8_t)(tmp>>15);\n");
                out.push_str("      { uint8_t p=(uint8_t)tmp; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); }\n");
                out.push_str("      s->cf=0; s->of=0; s->af_defined=0; }\n");
            }
            IrOp::TestAlImm8 { imm } => {
                let _ = writeln!(out, "    {{ uint8_t tmp = (uint8_t)((uint8_t)(ax & 0xFFu) & 0x{imm:02X}u); s->zf=(tmp==0); s->sf=(uint8_t)(tmp>>7); ");
                out.push_str("      { uint8_t p=tmp; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); } s->cf=0; s->of=0; s->af_defined=0; }\n");
            }
            IrOp::TestReg8Imm8 { reg, imm } => {
                let rv = match reg { crate::ir::Reg8::AL=>"(uint8_t)(ax & 0xFFu)", crate::ir::Reg8::AH=>"((uint8_t)((ax>>8)&0xFFu))", _=>"0u" };
                let _ = writeln!(out, "    {{ uint8_t tmp = (uint8_t)({rv} & 0x{imm:02X}u); s->zf=(tmp==0); s->sf=(uint8_t)(tmp>>7); ");
                out.push_str("      { uint8_t p=tmp; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); } s->cf=0; s->of=0; s->af_defined=0; }\n");
            }
            IrOp::TestReg8Reg8 { dst, src } => {
                let dv = match dst { crate::ir::Reg8::AL=>"(uint8_t)(ax & 0xFFu)", crate::ir::Reg8::AH=>"((uint8_t)((ax>>8)&0xFFu))", _=>"0u" };
                let sv = match src { crate::ir::Reg8::AL=>"(uint8_t)(ax & 0xFFu)", crate::ir::Reg8::AH=>"((uint8_t)((ax>>8)&0xFFu))", _=>"0u" };
                let _ = writeln!(out, "    {{ uint8_t tmp = (uint8_t)({dv} & {sv}); s->zf=(tmp==0); s->sf=(uint8_t)(tmp>>7); ");
                out.push_str("      { uint8_t p=tmp; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); } s->cf=0; s->of=0; s->af_defined=0; }\n");
            }
            IrOp::AndAlImm8 { imm } => {
                let _ = writeln!(out, "    {{ uint8_t tmp = (uint8_t)((uint8_t)(ax & 0xFFu) & 0x{imm:02X}u); ax = (uint16_t)((ax & 0xFF00u) | tmp); s->zf=(tmp==0); s->sf=(uint8_t)(tmp>>7); ");
                out.push_str("      { uint8_t p=tmp; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); } s->cf=0; s->of=0; s->af_defined=0; }\n");
            }
            IrOp::XorReg8Imm8 { reg, imm } => {
                let (get,set) = match reg {
                    crate::ir::Reg8::AL => ("(uint8_t)(ax & 0xFFu)", "ax = (uint16_t)((ax & 0xFF00u) | tmp);"),
                    crate::ir::Reg8::AH => ("((uint8_t)((ax>>8)&0xFFu))", "ax = (uint16_t)((ax & 0x00FFu) | ((uint16_t)tmp<<8));"),
                    _ => ("0u", "/* unsupported reg8 */"),
                };
                let _ = writeln!(out, "    {{ uint8_t tmp = (uint8_t)({get} ^ 0x{imm:02X}u); {set} s->zf=(tmp==0); s->sf=(uint8_t)(tmp>>7); ");
                out.push_str("      { uint8_t p=tmp; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); } s->cf=0; s->of=0; s->af_defined=0; }\n");
            }
            IrOp::NotReg8 { reg } => {
                let (get,set) = match reg {
                    crate::ir::Reg8::AL => ("(uint8_t)(ax & 0xFFu)", "ax = (uint16_t)((ax & 0xFF00u) | tmp);"),
                    crate::ir::Reg8::AH => ("((uint8_t)((ax>>8)&0xFFu))", "ax = (uint16_t)((ax & 0x00FFu) | ((uint16_t)tmp<<8));"),
                    _ => ("0u", "/* unsupported reg8 */"),
                };
                let _ = writeln!(out, "    {{ uint8_t tmp = (uint8_t)(~{get}); {set} }}");
            }
            IrOp::MovReg8Reg8 { dst, src } => {
                let sv = match src { crate::ir::Reg8::AL=>"(uint8_t)(ax & 0xFFu)", crate::ir::Reg8::AH=>"((uint8_t)((ax>>8)&0xFFu))", _=>"0u" };
                let set = match dst {
                    crate::ir::Reg8::AL=>"ax = (uint16_t)((ax & 0xFF00u) | v8);",
                    crate::ir::Reg8::AH=>"ax = (uint16_t)((ax & 0x00FFu) | ((uint16_t)v8<<8));",
                    _=>"/* unsupported reg8 */",
                };
                let _ = writeln!(out, "    {{ uint8_t v8 = {sv}; {set} }}");
            }
            IrOp::InAlDx => {
                out.push_str("    { uint8_t v8=0; int rc = (int)guest_port_in8(s, s->dx, &v8); if (rc != GUEST_IO_OK) { s->ax=ax; s->halted=1; s->error_code=(uint16_t)rc; return; } ax = (uint16_t)((ax & 0xFF00u) | v8); }\n");
            }
            IrOp::OutDxAl => {
                out.push_str("    { int rc = (int)guest_port_out8(s, s->dx, (uint8_t)(ax & 0xFFu)); if (rc != GUEST_IO_OK) { s->ax=ax; s->halted=1; s->error_code=(uint16_t)rc; return; } }\n");
            }
            IrOp::OrAxMem16 { addr } | IrOp::XorAxMem16 { addr } | IrOp::AndAxMem16 { addr } => {
                out.push_str("    { uint16_t value;\n");
                emit_mem_read(&mut out, *addr, "value");
                match effective_op {
                    IrOp::OrAxMem16 { .. } => out.push_str("      ax=(uint16_t)(ax|value);\n"),
                    IrOp::XorAxMem16 { .. } => out.push_str("      ax=(uint16_t)(ax^value);\n"),
                    IrOp::AndAxMem16 { .. } => out.push_str("      ax=(uint16_t)(ax&value);\n"),
                    _ => unreachable!(),
                }
                out.push_str("      s->zf=(ax==0); s->sf=(uint8_t)(ax>>15);\n");
                out.push_str("      { uint8_t p=(uint8_t)ax; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); }\n");
                out.push_str("      s->cf=0; s->of=0; s->af_defined=0; }\n");
            }
            IrOp::Jz { target_offset, fallthrough_offset } => {
                out.push_str("    guest_irq_instruction_retired(s);\n");
                let _ = writeln!(out, "    if (s->zf) goto loc_{target_offset:04X}; else goto loc_{fallthrough_offset:04X};");
                continue;
            }
            IrOp::Jne { target_offset, fallthrough_offset } => {
                out.push_str("    guest_irq_instruction_retired(s);\n");
                let _ = writeln!(out, "    if (!s->zf) goto loc_{target_offset:04X}; else goto loc_{fallthrough_offset:04X};");
                continue;
            }
            IrOp::Jcxz { target_offset, fallthrough_offset } => {
                out.push_str("    guest_irq_instruction_retired(s);\n");
                let _ = writeln!(out, "    if (s->cx == 0) goto loc_{target_offset:04X}; else goto loc_{fallthrough_offset:04X};");
                continue;
            }

            IrOp::Jmp { target_offset } => {
                out.push_str("    guest_irq_instruction_retired(s);\n");
                let _ = writeln!(out, "    goto loc_{target_offset:04X};");
                continue;
            }
            IrOp::Jcc { cond, target_offset, fallthrough_offset } => {
                let c = match cond {
                    crate::ir::Cond::O=>"s->of", crate::ir::Cond::No=>"!s->of", crate::ir::Cond::B=>"s->cf", crate::ir::Cond::Nb=>"!s->cf",
                    crate::ir::Cond::E=>"s->zf", crate::ir::Cond::Ne=>"!s->zf", crate::ir::Cond::Be=>"(s->cf || s->zf)", crate::ir::Cond::A=>"(!s->cf && !s->zf)",
                    crate::ir::Cond::S=>"s->sf", crate::ir::Cond::Ns=>"!s->sf", crate::ir::Cond::P=>"s->pf", crate::ir::Cond::Np=>"!s->pf",
                    crate::ir::Cond::L=>"(s->sf != s->of)", crate::ir::Cond::Ge=>"(s->sf == s->of)", crate::ir::Cond::Le=>"(s->zf || (s->sf != s->of))", crate::ir::Cond::G=>"(!s->zf && (s->sf == s->of))",
                };
                out.push_str("    guest_irq_instruction_retired(s);\n");
                let _ = writeln!(out, "    if ({c}) goto loc_{target_offset:04X}; else goto loc_{fallthrough_offset:04X};");
                continue;
            }
            IrOp::CmpAxImm16 { imm } => {
                let _ = writeln!(out, "    {{ uint16_t a=ax; uint16_t b=0x{imm:04X}u; uint32_t r=(uint32_t)a-(uint32_t)b; uint16_t rr=(uint16_t)r; s->cf=(a < b); s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); s->of=(uint8_t)((((a^b)&(a^rr))&0x8000u)!=0); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; }}");
            }
            IrOp::CmpAlImm8 { imm } => {
                let _ = writeln!(out, "    {{ uint8_t a=(uint8_t)(ax&0xFFu); uint8_t b=0x{imm:02X}u; uint16_t r=(uint16_t)a-(uint16_t)b; uint8_t rr=(uint8_t)r; s->cf=(a < b); s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); s->of=(uint8_t)((((a^b)&(a^rr))&0x80u)!=0); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; }}");
            }
            IrOp::TestAxImm16 { imm } => {
                let _ = writeln!(out, "    {{ uint16_t rr=(uint16_t)(ax & 0x{imm:04X}u); s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->cf=0; s->of=0; s->af_defined=0; }}");
            }
            IrOp::MovReg8Imm8 { reg, imm } => {
                let set = match reg {
                    crate::ir::Reg8::AL=>"ax = (uint16_t)((ax & 0xFF00u) | (uint16_t)v8);",
                    crate::ir::Reg8::AH=>"ax = (uint16_t)((ax & 0x00FFu) | ((uint16_t)v8<<8));",
                    _=>"/* unsupported reg8 imm */",
                };
                let _ = writeln!(out, "    {{ uint8_t v8 = 0x{imm:02X}u; {set} }}");
            }
            IrOp::PushReg16 { reg } => {
                let rv = match reg { crate::ir::Reg16::AX=>"ax", crate::ir::Reg16::CX=>"s->cx", crate::ir::Reg16::DX=>"s->dx", crate::ir::Reg16::BX=>"s->bx", crate::ir::Reg16::SP=>"s->sp", crate::ir::Reg16::BP=>"s->bp", crate::ir::Reg16::SI=>"s->si", crate::ir::Reg16::DI=>"s->di" };
                let _ = writeln!(out, "    if (!guest_push16(s, mem, mem_len, {rv})) {{ s->ax=ax; s->halted=1; s->error_code=2; return; }}");
            }
            IrOp::PopReg16 { reg } => {
                out.push_str("    { uint16_t v=0; if (!guest_pop16(s, mem, mem_len, &v)) { s->ax=ax; s->halted=1; s->error_code=2; return; } ");
                let set = match reg { crate::ir::Reg16::AX=>"ax=v;", crate::ir::Reg16::CX=>"s->cx=v;", crate::ir::Reg16::DX=>"s->dx=v;", crate::ir::Reg16::BX=>"s->bx=v;", crate::ir::Reg16::SP=>"s->sp=v;", crate::ir::Reg16::BP=>"s->bp=v;", crate::ir::Reg16::SI=>"s->si=v;", crate::ir::Reg16::DI=>"s->di=v;" };
                out.push_str(set);
                out.push_str(" }\n");
            }
            IrOp::PushSeg { seg } => {
                let rv = match seg { 0=>"s->es", 1=>"s->cs", 2=>"s->ss", 3=>"s->ds", 4=>"s->fs", 5=>"s->gs", _=>"s->cs" };
                let _ = writeln!(out, "    if (!guest_push16(s, mem, mem_len, {rv})) {{ s->ax=ax; s->halted=1; s->error_code=2; return; }}");
            }
            IrOp::PopSeg { seg } => {
                out.push_str("    { uint16_t v=0; if (!guest_pop16(s, mem, mem_len, &v)) { s->ax=ax; s->halted=1; s->error_code=2; return; } ");
                let set = match seg { 0=>"s->es=v;", 1=>"s->cs=v;", 2=>"s->ss=v;", 3=>"s->ds=v;", 4=>"s->fs=v;", 5=>"s->gs=v;", _=>"s->cs=v;" };
                out.push_str(set);
                out.push_str(" }\n");
            }
            IrOp::NotReg16 { reg } => {
                let (get,set) = match reg { crate::ir::Reg16::AX=>("ax".to_string(),"ax = (uint16_t)(~ax);".to_string()), crate::ir::Reg16::CX=>("s->cx".to_string(),"s->cx = (uint16_t)(~s->cx);".to_string()), crate::ir::Reg16::DX=>("s->dx".to_string(),"s->dx = (uint16_t)(~s->dx);".to_string()), crate::ir::Reg16::BX=>("s->bx".to_string(),"s->bx = (uint16_t)(~s->bx);".to_string()), crate::ir::Reg16::SP=>("s->sp".to_string(),"s->sp = (uint16_t)(~s->sp);".to_string()), crate::ir::Reg16::BP=>("s->bp".to_string(),"s->bp = (uint16_t)(~s->bp);".to_string()), crate::ir::Reg16::SI=>("s->si".to_string(),"s->si = (uint16_t)(~s->si);".to_string()), crate::ir::Reg16::DI=>("s->di".to_string(),"s->di = (uint16_t)(~s->di);".to_string()) };
                let _ = writeln!(out, "    {{ (void){get}; {set} }}");
            }
            IrOp::TestMem8Imm8 { addr, imm } => {
                let _ = writeln!(out, "    {{ uint8_t v=0; if (!guest_read8(mem, mem_len, s->ds, 0x{addr:04X}, &v)) {{ s->ax=ax; s->halted=1; s->error_code=2; return; }} uint8_t rr=(uint8_t)(v & 0x{imm:02X}u); s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->cf=0; s->of=0; s->af_defined=0; }}");
            }
            IrOp::MovSregToReg16 { dst, sreg } => {
                let sv = match sreg { 0=>"s->es", 1=>"s->cs", 2=>"s->ss", 3=>"s->ds", 4=>"s->fs", 5=>"s->gs", _=>"{ s->ax=ax; s->halted=1; s->error_code=2; return; } 0" };
                let set = match dst { crate::ir::Reg16::AX=>"ax = sv;".to_string(), crate::ir::Reg16::CX=>"s->cx = sv;".to_string(), crate::ir::Reg16::DX=>"s->dx = sv;".to_string(), crate::ir::Reg16::BX=>"s->bx = sv;".to_string(), crate::ir::Reg16::SP=>"s->sp = sv;".to_string(), crate::ir::Reg16::BP=>"s->bp = sv;".to_string(), crate::ir::Reg16::SI=>"s->si = sv;".to_string(), crate::ir::Reg16::DI=>"s->di = sv;".to_string() };
                let _ = writeln!(out, "    {{ uint16_t sv = {sv}; {set} }}");
            }
            IrOp::MovReg16ToSreg { sreg, src } => {
                let rv = match src { crate::ir::Reg16::AX=>"ax", crate::ir::Reg16::CX=>"s->cx", crate::ir::Reg16::DX=>"s->dx", crate::ir::Reg16::BX=>"s->bx", crate::ir::Reg16::SP=>"s->sp", crate::ir::Reg16::BP=>"s->bp", crate::ir::Reg16::SI=>"s->si", crate::ir::Reg16::DI=>"s->di" };
                let set = match sreg { 0=>"s->es = rv;", 1=>"s->cs = rv;", 2=>"s->ss = rv;", 3=>"s->ds = rv;", 4=>"s->fs = rv;", 5=>"s->gs = rv;", _=>"{ s->ax=ax; s->halted=1; s->error_code=2; return; }" };
                let _ = writeln!(out, "    {{ uint16_t rv = {rv}; {set} }}");
            }
            IrOp::AluReg16Imm { reg, op, imm } => {
                let rv = match reg { crate::ir::Reg16::AX=>"ax", crate::ir::Reg16::CX=>"s->cx", crate::ir::Reg16::DX=>"s->dx", crate::ir::Reg16::BX=>"s->bx", crate::ir::Reg16::SP=>"s->sp", crate::ir::Reg16::BP=>"s->bp", crate::ir::Reg16::SI=>"s->si", crate::ir::Reg16::DI=>"s->di" };
                let store = match reg { crate::ir::Reg16::AX=>"ax = rr;", crate::ir::Reg16::CX=>"s->cx = rr;", crate::ir::Reg16::DX=>"s->dx = rr;", crate::ir::Reg16::BX=>"s->bx = rr;", crate::ir::Reg16::SP=>"s->sp = rr;", crate::ir::Reg16::BP=>"s->bp = rr;", crate::ir::Reg16::SI=>"s->si = rr;", crate::ir::Reg16::DI=>"s->di = rr;" };
                match *op {
                    0 => { let _ = writeln!(out, "    {{ uint16_t a={rv}; uint16_t b=0x{imm:04X}u; uint32_t r=(uint32_t)a+(uint32_t)b; uint16_t rr=(uint16_t)r; s->cf=(r>0xFFFFu); s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); s->of=(uint8_t)((((~(a^b))&(a^rr))&0x8000u)!=0); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {store} }}"); }
                    1 => { let _ = writeln!(out, "    {{ uint16_t a={rv}; uint16_t b=0x{imm:04X}u; uint16_t rr=(uint16_t)(a|b); s->cf=0; s->of=0; s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {store} }}"); }
                    2 => { let _ = writeln!(out, "    {{ uint16_t a={rv}; uint16_t b=0x{imm:04X}u; uint32_t r=(uint32_t)a+(uint32_t)b+(uint32_t)(s->cf?1:0); uint16_t rr=(uint16_t)r; s->cf=(r>0xFFFFu); s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); s->of=(uint8_t)((((~(a^b))&(a^rr))&0x8000u)!=0); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {store} }}"); }
                    3 => { let _ = writeln!(out, "    {{ uint16_t a={rv}; uint16_t b=0x{imm:04X}u; uint32_t borrow=(uint32_t)b+(uint32_t)(s->cf?1:0); uint32_t r=(uint32_t)a-borrow; uint16_t rr=(uint16_t)r; s->cf=(a < borrow); s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); s->of=(uint8_t)((((a^b)&(a^rr))&0x8000u)!=0); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {store} }}"); }
                    4 => { let _ = writeln!(out, "    {{ uint16_t a={rv}; uint16_t b=0x{imm:04X}u; uint16_t rr=(uint16_t)(a&b); s->cf=0; s->of=0; s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {store} }}"); }
                    5 => { let _ = writeln!(out, "    {{ uint16_t a={rv}; uint16_t b=0x{imm:04X}u; uint32_t r=(uint32_t)a-(uint32_t)b; uint16_t rr=(uint16_t)r; s->cf=(a < b); s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); s->of=(uint8_t)((((a^b)&(a^rr))&0x8000u)!=0); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {store} }}"); }
                    6 => { let _ = writeln!(out, "    {{ uint16_t a={rv}; uint16_t b=0x{imm:04X}u; uint16_t rr=(uint16_t)(a^b); s->cf=0; s->of=0; s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {store} }}"); }
                    7 => { let _ = writeln!(out, "    {{ uint16_t a={rv}; uint16_t b=0x{imm:04X}u; uint32_t r=(uint32_t)a-(uint32_t)b; uint16_t rr=(uint16_t)r; s->cf=(a < b); s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); s->of=(uint8_t)((((a^b)&(a^rr))&0x8000u)!=0); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; }}"); }
                    _ => { let _ = writeln!(out, "    s->ax=ax; s->halted=1; s->error_code=2; return; /* unsupported ALU op */"); }
                }
            }
            IrOp::AluEa16Imm { ea, op, imm } => {
                let ea_e = ea_expr(ea); let seg = ea_seg(ea);
                let op = *op; let imm = *imm;
                let body = match op {
                    0 => format!("uint32_t r=(uint32_t)a+(uint32_t)0x{imm:04X}u; uint16_t rr=(uint16_t)r; s->cf=(r>0xFFFFu); s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); s->of=(uint8_t)((((~(a^0x{imm:04X}u))&(a^rr))&0x8000u)!=0); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; if(!guest_write16(mem,mem_len,{seg},ea,rr)){{s->ax=ax;s->halted=1;s->error_code=2;return;}}"),
                    1 => format!("uint16_t rr=(uint16_t)(a|0x{imm:04X}u); s->cf=0; s->of=0; s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; if(!guest_write16(mem,mem_len,{seg},ea,rr)){{s->ax=ax;s->halted=1;s->error_code=2;return;}}"),
                    4 => format!("uint16_t rr=(uint16_t)(a&0x{imm:04X}u); s->cf=0; s->of=0; s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; if(!guest_write16(mem,mem_len,{seg},ea,rr)){{s->ax=ax;s->halted=1;s->error_code=2;return;}}"),
                    5 => format!("uint16_t b=0x{imm:04X}u; uint32_t r=(uint32_t)a-(uint32_t)b; uint16_t rr=(uint16_t)r; s->cf=(a<b); s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); s->of=(uint8_t)((((a^b)&(a^rr))&0x8000u)!=0); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; if(!guest_write16(mem,mem_len,{seg},ea,rr)){{s->ax=ax;s->halted=1;s->error_code=2;return;}}"),
                    6 => format!("uint16_t rr=(uint16_t)(a^0x{imm:04X}u); s->cf=0; s->of=0; s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; if(!guest_write16(mem,mem_len,{seg},ea,rr)){{s->ax=ax;s->halted=1;s->error_code=2;return;}}"),
                    7 => format!("uint16_t b=0x{imm:04X}u; uint32_t r=(uint32_t)a-(uint32_t)b; uint16_t rr=(uint16_t)r; s->cf=(a<b); s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); s->of=(uint8_t)((((a^b)&(a^rr))&0x8000u)!=0); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0;"),
                    _ => "s->ax=ax; s->halted=1; s->error_code=2; return; /* unsupported ALU EA16 imm */".to_string(),
                };
                let _ = writeln!(out, "    {{ uint16_t a=0; uint16_t ea={ea_e}; if(!guest_read16(mem,mem_len,{seg},ea,&a)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} {body} }}");
            }
            IrOp::AluEa8Imm { ea, op, imm } => {
                let ea_e = ea_expr(ea); let seg = ea_seg(ea);
                let op = *op; let imm = *imm;
                let body = match op {
                    0 => format!("uint16_t r=(uint16_t)a+(uint16_t)0x{imm:02X}u; uint8_t rr=(uint8_t)r; s->cf=(r>0xFFu); s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); s->of=(uint8_t)((((~(a^0x{imm:02X}u))&(a^rr))&0x80u)!=0); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; if(!guest_write8(mem,mem_len,{seg},ea,rr)){{s->ax=ax;s->halted=1;s->error_code=2;return;}}"),
                    1 => format!("uint8_t rr=(uint8_t)(a|0x{imm:02X}u); s->cf=0; s->of=0; s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; if(!guest_write8(mem,mem_len,{seg},ea,rr)){{s->ax=ax;s->halted=1;s->error_code=2;return;}}"),
                    4 => format!("uint8_t rr=(uint8_t)(a&0x{imm:02X}u); s->cf=0; s->of=0; s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; if(!guest_write8(mem,mem_len,{seg},ea,rr)){{s->ax=ax;s->halted=1;s->error_code=2;return;}}"),
                    5 => format!("uint8_t b=0x{imm:02X}u; uint16_t r=(uint16_t)a-(uint16_t)b; uint8_t rr=(uint8_t)r; s->cf=(a<b); s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); s->of=(uint8_t)((((a^b)&(a^rr))&0x80u)!=0); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; if(!guest_write8(mem,mem_len,{seg},ea,rr)){{s->ax=ax;s->halted=1;s->error_code=2;return;}}"),
                    6 => format!("uint8_t rr=(uint8_t)(a^0x{imm:02X}u); s->cf=0; s->of=0; s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; if(!guest_write8(mem,mem_len,{seg},ea,rr)){{s->ax=ax;s->halted=1;s->error_code=2;return;}}"),
                    7 => format!("uint8_t b=0x{imm:02X}u; uint16_t r=(uint16_t)a-(uint16_t)b; uint8_t rr=(uint8_t)r; s->cf=(a<b); s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); s->of=(uint8_t)((((a^b)&(a^rr))&0x80u)!=0); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0;"),
                    _ => "s->ax=ax; s->halted=1; s->error_code=2; return; /* unsupported ALU EA8 imm */".to_string(),
                };
                let _ = writeln!(out, "    {{ uint8_t a=0; uint16_t ea={ea_e}; if(!guest_read8(mem,mem_len,{seg},ea,&a)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} {body} }}");
            }
            IrOp::ShiftEa16Imm8 { ea, op, count } => {
                let ea_e = ea_expr(ea); let seg = ea_seg(ea); let cnt = *count & 0x1F;
                match *op {
                    4 => { let _ = writeln!(out, "    {{ uint16_t a=0; uint16_t ea={ea_e}; if(!guest_read16(mem,mem_len,{seg},ea,&a)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} uint8_t c={cnt}; uint16_t rr=a; if(c>0){{ rr=(uint16_t)(a<<c); s->cf=(uint8_t)((a>>(16-c))&1); s->of=(uint8_t)(((rr>>15)^s->cf)&1); s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; if(!guest_write16(mem,mem_len,{seg},ea,rr)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} }} }}"); }
                    5 => { let _ = writeln!(out, "    {{ uint16_t a=0; uint16_t ea={ea_e}; if(!guest_read16(mem,mem_len,{seg},ea,&a)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} uint8_t c={cnt}; uint16_t rr=a; if(c>0){{ rr=(uint16_t)(a>>c); s->cf=(uint8_t)((a>>(c-1))&1); s->of=(uint8_t)((a>>15)&1); s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; if(!guest_write16(mem,mem_len,{seg},ea,rr)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} }} }}"); }
                    7 => { let _ = writeln!(out, "    {{ uint16_t a=0; uint16_t ea={ea_e}; if(!guest_read16(mem,mem_len,{seg},ea,&a)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} uint8_t c={cnt}; uint16_t rr=a; if(c>0){{ rr=(uint16_t)(((int16_t)a)>>c); s->cf=(uint8_t)((a>>(c-1))&1); s->of=0; s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; if(!guest_write16(mem,mem_len,{seg},ea,rr)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} }} }}"); }
                    _ => { out.push_str("    s->ax=ax; s->halted=1; s->error_code=2; return; /* unsupported shift EA16 imm op */\n"); continue; }
                }
            }
            IrOp::ShiftEa16Cl { ea, op } => {
                let ea_e = ea_expr(ea); let seg = ea_seg(ea);
                match *op {
                    4 => { let _ = writeln!(out, "    {{ uint16_t a=0; uint16_t ea={ea_e}; if(!guest_read16(mem,mem_len,{seg},ea,&a)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} uint8_t c=(uint8_t)(s->cx&0x1Fu); uint16_t rr=a; if(c>0){{ rr=(uint16_t)(a<<c); s->cf=(uint8_t)((a>>(16-c))&1); s->of=(uint8_t)(((rr>>15)^s->cf)&1); s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; if(!guest_write16(mem,mem_len,{seg},ea,rr)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} }} }}"); }
                    5 => { let _ = writeln!(out, "    {{ uint16_t a=0; uint16_t ea={ea_e}; if(!guest_read16(mem,mem_len,{seg},ea,&a)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} uint8_t c=(uint8_t)(s->cx&0x1Fu); uint16_t rr=a; if(c>0){{ rr=(uint16_t)(a>>c); s->cf=(uint8_t)((a>>(c-1))&1); s->of=(uint8_t)((a>>15)&1); s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; if(!guest_write16(mem,mem_len,{seg},ea,rr)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} }} }}"); }
                    7 => { let _ = writeln!(out, "    {{ uint16_t a=0; uint16_t ea={ea_e}; if(!guest_read16(mem,mem_len,{seg},ea,&a)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} uint8_t c=(uint8_t)(s->cx&0x1Fu); uint16_t rr=a; if(c>0){{ rr=(uint16_t)(((int16_t)a)>>c); s->cf=(uint8_t)((a>>(c-1))&1); s->of=0; s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; if(!guest_write16(mem,mem_len,{seg},ea,rr)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} }} }}"); }
                    _ => { out.push_str("    s->ax=ax; s->halted=1; s->error_code=2; return; /* unsupported shift EA16 CL op */\n"); continue; }
                }
            }
            IrOp::ShiftEa8Imm8 { ea, op, count } => {
                let ea_e = ea_expr(ea); let seg = ea_seg(ea); let cnt = *count & 0x1F;
                match *op {
                    4 => { let _ = writeln!(out, "    {{ uint8_t a=0; uint16_t ea={ea_e}; if(!guest_read8(mem,mem_len,{seg},ea,&a)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} uint8_t c={cnt}; uint8_t rr=a; if(c>0){{ rr=(uint8_t)(a<<c); s->cf=(uint8_t)((a>>(8-c))&1); s->of=(uint8_t)(((rr>>7)^s->cf)&1); s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; if(!guest_write8(mem,mem_len,{seg},ea,rr)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} }} }}"); }
                    5 => { let _ = writeln!(out, "    {{ uint8_t a=0; uint16_t ea={ea_e}; if(!guest_read8(mem,mem_len,{seg},ea,&a)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} uint8_t c={cnt}; uint8_t rr=a; if(c>0){{ rr=(uint8_t)(a>>c); s->cf=(uint8_t)((a>>(c-1))&1); s->of=(uint8_t)((a>>7)&1); s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; if(!guest_write8(mem,mem_len,{seg},ea,rr)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} }} }}"); }
                    7 => { let _ = writeln!(out, "    {{ uint8_t a=0; uint16_t ea={ea_e}; if(!guest_read8(mem,mem_len,{seg},ea,&a)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} uint8_t c={cnt}; uint8_t rr=a; if(c>0){{ rr=(uint8_t)(((int8_t)a)>>c); s->cf=(uint8_t)((a>>(c-1))&1); s->of=0; s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; if(!guest_write8(mem,mem_len,{seg},ea,rr)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} }} }}"); }
                    _ => { out.push_str("    s->ax=ax; s->halted=1; s->error_code=2; return; /* unsupported shift EA8 imm op */\n"); continue; }
                }
            }
            IrOp::ShiftEa8Cl { ea, op } => {
                let ea_e = ea_expr(ea); let seg = ea_seg(ea);
                match *op {
                    4 => { let _ = writeln!(out, "    {{ uint8_t a=0; uint16_t ea={ea_e}; if(!guest_read8(mem,mem_len,{seg},ea,&a)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} uint8_t c=(uint8_t)(s->cx&0x1Fu); uint8_t rr=a; if(c>0){{ rr=(uint8_t)(a<<c); s->cf=(uint8_t)((a>>(8-c))&1); s->of=(uint8_t)(((rr>>7)^s->cf)&1); s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; if(!guest_write8(mem,mem_len,{seg},ea,rr)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} }} }}"); }
                    5 => { let _ = writeln!(out, "    {{ uint8_t a=0; uint16_t ea={ea_e}; if(!guest_read8(mem,mem_len,{seg},ea,&a)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} uint8_t c=(uint8_t)(s->cx&0x1Fu); uint8_t rr=a; if(c>0){{ rr=(uint8_t)(a>>c); s->cf=(uint8_t)((a>>(c-1))&1); s->of=(uint8_t)((a>>7)&1); s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; if(!guest_write8(mem,mem_len,{seg},ea,rr)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} }} }}"); }
                    7 => { let _ = writeln!(out, "    {{ uint8_t a=0; uint16_t ea={ea_e}; if(!guest_read8(mem,mem_len,{seg},ea,&a)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} uint8_t c=(uint8_t)(s->cx&0x1Fu); uint8_t rr=a; if(c>0){{ rr=(uint8_t)(((int8_t)a)>>c); s->cf=(uint8_t)((a>>(c-1))&1); s->of=0; s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; if(!guest_write8(mem,mem_len,{seg},ea,rr)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} }} }}"); }
                    _ => { out.push_str("    s->ax=ax; s->halted=1; s->error_code=2; return; /* unsupported shift EA8 CL op */\n"); continue; }
                }
            }
            IrOp::MovEa16ToSreg { sreg, ea } => {
                let ea_e = ea_expr(ea); let seg = ea_seg(ea);
                let dst = match sreg { 0=>"s->es", 1=>"s->cs", 2=>"s->ss", 3=>"s->ds", 4=>"s->fs", 5=>"s->gs", _=> { out.push_str("    s->ax=ax; s->halted=1; s->error_code=2; return; /* unsupported MOV Sreg,ea */\n"); continue; } };
                let _ = writeln!(out, "    {{ uint16_t v=0; uint16_t ea={ea_e}; if(!guest_read16(mem,mem_len,{seg},ea,&v)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} {dst}=v; }}");
            }
            IrOp::MovSregToEa16 { ea, sreg } => {
                let ea_e = ea_expr(ea); let seg = ea_seg(ea);
                let src = match sreg { 0=>"s->es", 1=>"s->cs", 2=>"s->ss", 3=>"s->ds", 4=>"s->fs", 5=>"s->gs", _=> { out.push_str("    s->ax=ax; s->halted=1; s->error_code=2; return; /* unsupported MOV ea,Sreg */\n"); continue; } };
                let _ = writeln!(out, "    {{ uint16_t ea={ea_e}; if(!guest_write16(mem,mem_len,{seg},ea,{src})){{s->ax=ax;s->halted=1;s->error_code=2;return;}} }}");
            }
            IrOp::AluReg8Imm { reg, op, imm } => {
                let get = match reg { crate::ir::Reg8::AL=>"(uint8_t)(ax&0xFFu)".to_string(), crate::ir::Reg8::AH=>"((uint8_t)(ax>>8))".to_string(), crate::ir::Reg8::CL=>"(uint8_t)(s->cx&0xFFu)".to_string(), crate::ir::Reg8::CH=>"((uint8_t)(s->cx>>8))".to_string(), crate::ir::Reg8::DL=>"(uint8_t)(s->dx&0xFFu)".to_string(), crate::ir::Reg8::DH=>"((uint8_t)(s->dx>>8))".to_string(), crate::ir::Reg8::BL=>"(uint8_t)(s->bx&0xFFu)".to_string(), crate::ir::Reg8::BH=>"((uint8_t)(s->bx>>8))".to_string() };
                let store = match reg { crate::ir::Reg8::AL=>"ax = (uint16_t)((ax & 0xFF00u) | (uint16_t)rr);", crate::ir::Reg8::AH=>"ax = (uint16_t)((ax & 0x00FFu) | ((uint16_t)rr<<8));", crate::ir::Reg8::CL=>"s->cx = (uint16_t)((s->cx & 0xFF00u) | (uint16_t)rr);", crate::ir::Reg8::CH=>"s->cx = (uint16_t)((s->cx & 0x00FFu) | ((uint16_t)rr<<8));", crate::ir::Reg8::DL=>"s->dx = (uint16_t)((s->dx & 0xFF00u) | (uint16_t)rr);", crate::ir::Reg8::DH=>"s->dx = (uint16_t)((s->dx & 0x00FFu) | ((uint16_t)rr<<8));", crate::ir::Reg8::BL=>"s->bx = (uint16_t)((s->bx & 0xFF00u) | (uint16_t)rr);", crate::ir::Reg8::BH=>"s->bx = (uint16_t)((s->bx & 0x00FFu) | ((uint16_t)rr<<8));" };
                match *op {
                    0 => { let _ = writeln!(out, "    {{ uint8_t a={get}; uint8_t b=0x{imm:02X}u; uint16_t r=(uint16_t)a+(uint16_t)b; uint8_t rr=(uint8_t)r; s->cf=(r>0xFFu); s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); s->of=(uint8_t)((((~(a^b))&(a^rr))&0x80u)!=0); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {store} }}"); }
                    1 => { let _ = writeln!(out, "    {{ uint8_t a={get}; uint8_t b=0x{imm:02X}u; uint8_t rr=(uint8_t)(a|b); s->cf=0; s->of=0; s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {store} }}"); }
                    4 => { let _ = writeln!(out, "    {{ uint8_t a={get}; uint8_t b=0x{imm:02X}u; uint8_t rr=(uint8_t)(a&b); s->cf=0; s->of=0; s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {store} }}"); }
                    5 => { let _ = writeln!(out, "    {{ uint8_t a={get}; uint8_t b=0x{imm:02X}u; uint16_t r=(uint16_t)a-(uint16_t)b; uint8_t rr=(uint8_t)r; s->cf=(a < b); s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); s->of=(uint8_t)((((a^b)&(a^rr))&0x80u)!=0); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {store} }}"); }
                    6 => { let _ = writeln!(out, "    {{ uint8_t a={get}; uint8_t b=0x{imm:02X}u; uint8_t rr=(uint8_t)(a^b); s->cf=0; s->of=0; s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {store} }}"); }
                    7 => { let _ = writeln!(out, "    {{ uint8_t a={get}; uint8_t b=0x{imm:02X}u; uint16_t r=(uint16_t)a-(uint16_t)b; uint8_t rr=(uint8_t)r; s->cf=(a < b); s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); s->of=(uint8_t)((((a^b)&(a^rr))&0x80u)!=0); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; }}"); }
                    _ => { let _ = writeln!(out, "    s->ax=ax; s->halted=1; s->error_code=2; return; /* unsupported ALU8 op */"); }
                }
            }
            IrOp::ShiftReg16Imm8 { reg, op, count } => {
                let rv = match reg { crate::ir::Reg16::AX=>"ax", crate::ir::Reg16::CX=>"s->cx", crate::ir::Reg16::DX=>"s->dx", crate::ir::Reg16::BX=>"s->bx", crate::ir::Reg16::SP=>"s->sp", crate::ir::Reg16::BP=>"s->bp", crate::ir::Reg16::SI=>"s->si", crate::ir::Reg16::DI=>"s->di" };
                let store = match reg { crate::ir::Reg16::AX=>"ax = rr;", crate::ir::Reg16::CX=>"s->cx = rr;", crate::ir::Reg16::DX=>"s->dx = rr;", crate::ir::Reg16::BX=>"s->bx = rr;", crate::ir::Reg16::SP=>"s->sp = rr;", crate::ir::Reg16::BP=>"s->bp = rr;", crate::ir::Reg16::SI=>"s->si = rr;", crate::ir::Reg16::DI=>"s->di = rr;" };
                let cnt = *count & 0x1F;
                match *op {
                    4 => { let _ = writeln!(out, "    {{ uint16_t a={rv}; uint8_t c={cnt}; uint16_t rr=a; if(c>0){{ rr=(uint16_t)(a<<c); s->cf=(uint8_t)((a>>(16-c))&1); s->of=(uint8_t)(((rr>>15) ^ s->cf)&1); s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {store} }} }}"); }
                    5 => { let _ = writeln!(out, "    {{ uint16_t a={rv}; uint8_t c={cnt}; uint16_t rr=a; if(c>0){{ rr=(uint16_t)(a>>c); s->cf=(uint8_t)((a>>(c-1))&1); s->of=(uint8_t)((a>>15)&1); s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {store} }} }}"); }
                    7 => { let _ = writeln!(out, "    {{ uint16_t a={rv}; uint8_t c={cnt}; uint16_t rr=a; if(c>0){{ rr=(uint16_t)(((int16_t)a)>>c); s->cf=(uint8_t)((a>>(c-1))&1); s->of=0; s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {store} }} }}"); }
                    _ => { let _ = writeln!(out, "    s->ax=ax; s->halted=1; s->error_code=2; return; /* unsupported shift op */"); }
                }
            }
            IrOp::ShiftReg8Imm8 { reg, op, count } => {
                let get = match reg { crate::ir::Reg8::AL=>"(uint8_t)(ax&0xFFu)".to_string(), crate::ir::Reg8::AH=>"((uint8_t)(ax>>8))".to_string(), crate::ir::Reg8::CL=>"(uint8_t)(s->cx&0xFFu)".to_string(), crate::ir::Reg8::CH=>"((uint8_t)(s->cx>>8))".to_string(), crate::ir::Reg8::DL=>"(uint8_t)(s->dx&0xFFu)".to_string(), crate::ir::Reg8::DH=>"((uint8_t)(s->dx>>8))".to_string(), crate::ir::Reg8::BL=>"(uint8_t)(s->bx&0xFFu)".to_string(), crate::ir::Reg8::BH=>"((uint8_t)(s->bx>>8))".to_string() };
                let store = match reg { crate::ir::Reg8::AL=>"ax=(uint16_t)((ax&0xFF00u)|rr);", crate::ir::Reg8::AH=>"ax=(uint16_t)((ax&0x00FFu)|((uint16_t)rr<<8));", crate::ir::Reg8::CL=>"s->cx=(uint16_t)((s->cx&0xFF00u)|rr);", crate::ir::Reg8::CH=>"s->cx=(uint16_t)((s->cx&0x00FFu)|((uint16_t)rr<<8));", crate::ir::Reg8::DL=>"s->dx=(uint16_t)((s->dx&0xFF00u)|rr);", crate::ir::Reg8::DH=>"s->dx=(uint16_t)((s->dx&0x00FFu)|((uint16_t)rr<<8));", crate::ir::Reg8::BL=>"s->bx=(uint16_t)((s->bx&0xFF00u)|rr);", crate::ir::Reg8::BH=>"s->bx=(uint16_t)((s->bx&0x00FFu)|((uint16_t)rr<<8));" };
                let c = *count & 0x1F;
                match *op {
                    4 => { let _ = writeln!(out, "    {{ uint8_t a={get}; uint8_t c={c}; uint8_t rr=a; if(c>0){{ rr=(uint8_t)(a<<c); s->cf=(uint8_t)((a>>(8-c))&1); s->of=(uint8_t)(((rr>>7)^s->cf)&1); s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {store} }} }}"); }
                    5 => { let _ = writeln!(out, "    {{ uint8_t a={get}; uint8_t c={c}; uint8_t rr=a; if(c>0){{ rr=(uint8_t)(a>>c); s->cf=(uint8_t)((a>>(c-1))&1); s->of=(uint8_t)((a>>7)&1); s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {store} }} }}"); }
                    7 => { let _ = writeln!(out, "    {{ uint8_t a={get}; uint8_t c={c}; uint8_t rr=a; if(c>0){{ rr=(uint8_t)(((int8_t)a)>>c); s->cf=(uint8_t)((a>>(c-1))&1); s->of=0; s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {store} }} }}"); }
                    _ => { let _ = writeln!(out, "    s->ax=ax; s->halted=1; s->error_code=2; return; /* unsupported shift8 op */"); }
                }
            }
            IrOp::ShiftReg8Cl { reg, op } => {
                let get = match reg { crate::ir::Reg8::AL=>"(uint8_t)(ax&0xFFu)".to_string(), crate::ir::Reg8::AH=>"((uint8_t)(ax>>8))".to_string(), crate::ir::Reg8::CL=>"(uint8_t)(s->cx&0xFFu)".to_string(), crate::ir::Reg8::CH=>"((uint8_t)(s->cx>>8))".to_string(), crate::ir::Reg8::DL=>"(uint8_t)(s->dx&0xFFu)".to_string(), crate::ir::Reg8::DH=>"((uint8_t)(s->dx>>8))".to_string(), crate::ir::Reg8::BL=>"(uint8_t)(s->bx&0xFFu)".to_string(), crate::ir::Reg8::BH=>"((uint8_t)(s->bx>>8))".to_string() };
                let store = match reg { crate::ir::Reg8::AL=>"ax=(uint16_t)((ax&0xFF00u)|rr);", crate::ir::Reg8::AH=>"ax=(uint16_t)((ax&0x00FFu)|((uint16_t)rr<<8));", crate::ir::Reg8::CL=>"s->cx=(uint16_t)((s->cx&0xFF00u)|rr);", crate::ir::Reg8::CH=>"s->cx=(uint16_t)((s->cx&0x00FFu)|((uint16_t)rr<<8));", crate::ir::Reg8::DL=>"s->dx=(uint16_t)((s->dx&0xFF00u)|rr);", crate::ir::Reg8::DH=>"s->dx=(uint16_t)((s->dx&0x00FFu)|((uint16_t)rr<<8));", crate::ir::Reg8::BL=>"s->bx=(uint16_t)((s->bx&0xFF00u)|rr);", crate::ir::Reg8::BH=>"s->bx=(uint16_t)((s->bx&0x00FFu)|((uint16_t)rr<<8));" };
                match *op {
                    4 => { let _ = writeln!(out, "    {{ uint8_t a={get}; uint8_t c=(uint8_t)(s->cx&0x1Fu); uint8_t rr=a; if(c>0){{ rr=(uint8_t)(a<<c); s->cf=(uint8_t)((a>>(8-c))&1); s->of=(uint8_t)(((rr>>7)^s->cf)&1); s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {store} }} }}"); }
                    5 => { let _ = writeln!(out, "    {{ uint8_t a={get}; uint8_t c=(uint8_t)(s->cx&0x1Fu); uint8_t rr=a; if(c>0){{ rr=(uint8_t)(a>>c); s->cf=(uint8_t)((a>>(c-1))&1); s->of=(uint8_t)((a>>7)&1); s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {store} }} }}"); }
                    7 => { let _ = writeln!(out, "    {{ uint8_t a={get}; uint8_t c=(uint8_t)(s->cx&0x1Fu); uint8_t rr=a; if(c>0){{ rr=(uint8_t)(((int8_t)a)>>c); s->cf=(uint8_t)((a>>(c-1))&1); s->of=0; s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {store} }} }}"); }
                    _ => { let _ = writeln!(out, "    s->ax=ax; s->halted=1; s->error_code=2; return; /* unsupported shift8 CL op */"); }
                }
            }
            IrOp::ShiftReg16Cl { reg, op } => {
                let rv = match reg { crate::ir::Reg16::AX=>"ax", crate::ir::Reg16::CX=>"s->cx", crate::ir::Reg16::DX=>"s->dx", crate::ir::Reg16::BX=>"s->bx", crate::ir::Reg16::SP=>"s->sp", crate::ir::Reg16::BP=>"s->bp", crate::ir::Reg16::SI=>"s->si", crate::ir::Reg16::DI=>"s->di" };
                let store = match reg { crate::ir::Reg16::AX=>"ax = rr;", crate::ir::Reg16::CX=>"s->cx = rr;", crate::ir::Reg16::DX=>"s->dx = rr;", crate::ir::Reg16::BX=>"s->bx = rr;", crate::ir::Reg16::SP=>"s->sp = rr;", crate::ir::Reg16::BP=>"s->bp = rr;", crate::ir::Reg16::SI=>"s->si = rr;", crate::ir::Reg16::DI=>"s->di = rr;" };
                match *op {
                    4 => { let _ = writeln!(out, "    {{ uint16_t a={rv}; uint8_t c=(uint8_t)(s->cx & 0x1Fu); uint16_t rr=a; if(c>0){{ rr=(uint16_t)(a<<c); s->cf=(uint8_t)((a>>(16-c))&1); s->of=(uint8_t)(((rr>>15) ^ s->cf)&1); s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {store} }} }}"); }
                    5 => { let _ = writeln!(out, "    {{ uint16_t a={rv}; uint8_t c=(uint8_t)(s->cx & 0x1Fu); uint16_t rr=a; if(c>0){{ rr=(uint16_t)(a>>c); s->cf=(uint8_t)((a>>(c-1))&1); s->of=(uint8_t)((a>>15)&1); s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {store} }} }}"); }
                    7 => { let _ = writeln!(out, "    {{ uint16_t a={rv}; uint8_t c=(uint8_t)(s->cx & 0x1Fu); uint16_t rr=a; if(c>0){{ rr=(uint16_t)(((int16_t)a)>>c); s->cf=(uint8_t)((a>>(c-1))&1); s->of=0; s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {store} }} }}"); }
                    _ => { let _ = writeln!(out, "    s->ax=ax; s->halted=1; s->error_code=2; return; /* unsupported shift CL op */"); }
                }
            }
            IrOp::LoadReg16Ea { dst, ea } => {
                let ea_e = ea_expr(ea); let seg = ea_seg(ea);
                let set = match dst { crate::ir::Reg16::AX=>"ax = v;".to_string(), crate::ir::Reg16::CX=>"s->cx = v;".to_string(), crate::ir::Reg16::DX=>"s->dx = v;".to_string(), crate::ir::Reg16::BX=>"s->bx = v;".to_string(), crate::ir::Reg16::SP=>"s->sp = v;".to_string(), crate::ir::Reg16::BP=>"s->bp = v;".to_string(), crate::ir::Reg16::SI=>"s->si = v;".to_string(), crate::ir::Reg16::DI=>"s->di = v;".to_string() };
                let _ = writeln!(out, "    {{ uint16_t ea = {ea_e}; uint16_t v=0; if (!guest_read16(mem, mem_len, {seg}, ea, &v)) {{ s->ax=ax; s->halted=1; s->error_code=2; return; }} {set} }}");
            }
            IrOp::StoreEaReg16 { ea, src } => {
                let ea_e = ea_expr(ea); let seg = ea_seg(ea);
                let rv = match src { crate::ir::Reg16::AX=>"ax", crate::ir::Reg16::CX=>"s->cx", crate::ir::Reg16::DX=>"s->dx", crate::ir::Reg16::BX=>"s->bx", crate::ir::Reg16::SP=>"s->sp", crate::ir::Reg16::BP=>"s->bp", crate::ir::Reg16::SI=>"s->si", crate::ir::Reg16::DI=>"s->di" };
                let _ = writeln!(out, "    {{ uint16_t ea = {ea_e}; if (!guest_write16(mem, mem_len, {seg}, ea, {rv})) {{ s->ax=ax; s->halted=1; s->error_code=2; return; }} }}");
            }
            IrOp::LoadReg8Ea { dst, ea } => {
                let ea_e = ea_expr(ea); let seg = ea_seg(ea);
                let set = match dst { crate::ir::Reg8::AL=>"ax = (uint16_t)((ax & 0xFF00u) | (uint16_t)v);", crate::ir::Reg8::AH=>"ax = (uint16_t)((ax & 0x00FFu) | ((uint16_t)v<<8));", crate::ir::Reg8::CL=>"s->cx = (uint16_t)((s->cx & 0xFF00u) | (uint16_t)v);", crate::ir::Reg8::CH=>"s->cx = (uint16_t)((s->cx & 0x00FFu) | ((uint16_t)v<<8));", crate::ir::Reg8::DL=>"s->dx = (uint16_t)((s->dx & 0xFF00u) | (uint16_t)v);", crate::ir::Reg8::DH=>"s->dx = (uint16_t)((s->dx & 0x00FFu) | ((uint16_t)v<<8));", crate::ir::Reg8::BL=>"s->bx = (uint16_t)((s->bx & 0xFF00u) | (uint16_t)v);", crate::ir::Reg8::BH=>"s->bx = (uint16_t)((s->bx & 0x00FFu) | ((uint16_t)v<<8));" };
                let _ = writeln!(out, "    {{ uint16_t ea = {ea_e}; uint8_t v=0; if (!guest_read8(mem, mem_len, {seg}, ea, &v)) {{ s->ax=ax; s->halted=1; s->error_code=2; return; }} {set} }}");
            }
            IrOp::StoreEaReg8 { ea, src } => {
                let ea_e = ea_expr(ea); let seg = ea_seg(ea);
                let rv = match src { crate::ir::Reg8::AL=>"(uint8_t)(ax&0xFFu)", crate::ir::Reg8::AH=>"((uint8_t)(ax>>8))", crate::ir::Reg8::CL=>"(uint8_t)(s->cx&0xFFu)", crate::ir::Reg8::CH=>"((uint8_t)(s->cx>>8))", crate::ir::Reg8::DL=>"(uint8_t)(s->dx&0xFFu)", crate::ir::Reg8::DH=>"((uint8_t)(s->dx>>8))", crate::ir::Reg8::BL=>"(uint8_t)(s->bx&0xFFu)", crate::ir::Reg8::BH=>"((uint8_t)(s->bx>>8))" };
                let _ = writeln!(out, "    {{ uint16_t ea = {ea_e}; if (!guest_write8(mem, mem_len, {seg}, ea, {rv})) {{ s->ax=ax; s->halted=1; s->error_code=2; return; }} }}");
            }
            IrOp::StoreEaImm16 { ea, imm } => {
                let ea_e = ea_expr(ea); let seg = ea_seg(ea);
                let _ = writeln!(out, "    {{ uint16_t ea = {ea_e}; if (!guest_write16(mem, mem_len, {seg}, ea, 0x{imm:04X}u)) {{ s->ax=ax; s->halted=1; s->error_code=2; return; }} }}");
            }
            IrOp::StoreEaImm8 { ea, imm } => {
                let ea_e = ea_expr(ea); let seg = ea_seg(ea);
                let _ = writeln!(out, "    {{ uint16_t ea = {ea_e}; if (!guest_write8(mem, mem_len, {seg}, ea, 0x{imm:02X}u)) {{ s->ax=ax; s->halted=1; s->error_code=2; return; }} }}");
            }
            IrOp::LoadAlMem16 { addr } => {
                let _ = writeln!(out, "    {{ uint8_t v=0; if (!guest_read8(mem, mem_len, s->ds, 0x{addr:04X}, &v)) {{ s->ax=ax; s->halted=1; s->error_code=2; return; }} ax = (uint16_t)((ax & 0xFF00u) | (uint16_t)v); }}");
            }
            IrOp::StoreMem16Al { addr } => {
                let _ = writeln!(out, "    {{ if (!guest_write8(mem, mem_len, s->ds, 0x{addr:04X}, (uint8_t)(ax&0xFFu))) {{ s->ax=ax; s->halted=1; s->error_code=2; return; }} }}");
            }
            IrOp::TestEaReg8 { ea, src } => {
                let ea_e = ea_expr(ea); let seg = ea_seg(ea);
                let rv = match src { crate::ir::Reg8::AL=>"(uint8_t)(ax&0xFFu)", crate::ir::Reg8::AH=>"((uint8_t)(ax>>8))", crate::ir::Reg8::CL=>"(uint8_t)(s->cx&0xFFu)", crate::ir::Reg8::CH=>"((uint8_t)(s->cx>>8))", crate::ir::Reg8::DL=>"(uint8_t)(s->dx&0xFFu)", crate::ir::Reg8::DH=>"((uint8_t)(s->dx>>8))", crate::ir::Reg8::BL=>"(uint8_t)(s->bx&0xFFu)", crate::ir::Reg8::BH=>"((uint8_t)(s->bx>>8))" };
                let _ = writeln!(out, "    {{ uint16_t ea = {ea_e}; uint8_t v=0; if (!guest_read8(mem, mem_len, {seg}, ea, &v)) {{ s->ax=ax; s->halted=1; s->error_code=2; return; }} uint8_t rr=(uint8_t)(v & {rv}); s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->cf=0; s->of=0; s->af_defined=0; }}");
            }
            IrOp::TestReg16Reg16 { dst, src } => {
                let lv = match dst { crate::ir::Reg16::AX=>"ax", crate::ir::Reg16::CX=>"s->cx", crate::ir::Reg16::DX=>"s->dx", crate::ir::Reg16::BX=>"s->bx", crate::ir::Reg16::SP=>"s->sp", crate::ir::Reg16::BP=>"s->bp", crate::ir::Reg16::SI=>"s->si", crate::ir::Reg16::DI=>"s->di" };
                let rv = match src { crate::ir::Reg16::AX=>"ax", crate::ir::Reg16::CX=>"s->cx", crate::ir::Reg16::DX=>"s->dx", crate::ir::Reg16::BX=>"s->bx", crate::ir::Reg16::SP=>"s->sp", crate::ir::Reg16::BP=>"s->bp", crate::ir::Reg16::SI=>"s->si", crate::ir::Reg16::DI=>"s->di" };
                let _ = writeln!(out, "    {{ uint16_t rr=(uint16_t)({lv} & {rv}); s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->cf=0; s->of=0; s->af_defined=0; }}");
            }
            IrOp::TestEaReg16 { ea, src } => {
                let ea_e = ea_expr(ea); let seg = ea_seg(ea);
                let rv = match src { crate::ir::Reg16::AX=>"ax", crate::ir::Reg16::CX=>"s->cx", crate::ir::Reg16::DX=>"s->dx", crate::ir::Reg16::BX=>"s->bx", crate::ir::Reg16::SP=>"s->sp", crate::ir::Reg16::BP=>"s->bp", crate::ir::Reg16::SI=>"s->si", crate::ir::Reg16::DI=>"s->di" };
                let _ = writeln!(out, "    {{ uint16_t ea = {ea_e}; uint16_t v=0; if (!guest_read16(mem, mem_len, {seg}, ea, &v)) {{ s->ax=ax; s->halted=1; s->error_code=2; return; }} uint16_t rr=(uint16_t)(v & {rv}); s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->cf=0; s->of=0; s->af_defined=0; }}");
            }
            IrOp::TestEa16Imm16 { ea, imm } => {
                let ea_e = ea_expr(ea); let seg = ea_seg(ea);
                let _ = writeln!(out, "    {{ uint16_t ea = {ea_e}; uint16_t v=0; if (!guest_read16(mem, mem_len, {seg}, ea, &v)) {{ s->ax=ax; s->halted=1; s->error_code=2; return; }} uint16_t rr=(uint16_t)(v & 0x{imm:04X}u); s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->cf=0; s->of=0; s->af_defined=0; }}");
            }
            IrOp::TestEa8Imm8 { ea, imm } => {
                let ea_e = ea_expr(ea); let seg = ea_seg(ea);
                let _ = writeln!(out, "    {{ uint16_t ea = {ea_e}; uint8_t v=0; if (!guest_read8(mem, mem_len, {seg}, ea, &v)) {{ s->ax=ax; s->halted=1; s->error_code=2; return; }} uint8_t rr=(uint8_t)(v & 0x{imm:02X}u); s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->cf=0; s->of=0; s->af_defined=0; }}");
            }
            IrOp::NotEa16 { ea } => {
                let ea_e = ea_expr(ea); let seg = ea_seg(ea);
                let _ = writeln!(out, "    {{ uint16_t ea = {ea_e}; uint16_t v=0; if (!guest_read16(mem, mem_len, {seg}, ea, &v)) {{ s->ax=ax; s->halted=1; s->error_code=2; return; }} v=(uint16_t)(~v); if (!guest_write16(mem, mem_len, {seg}, ea, v)) {{ s->ax=ax; s->halted=1; s->error_code=2; return; }} }}");
            }
            IrOp::NotEa8 { ea } => {
                let ea_e = ea_expr(ea); let seg = ea_seg(ea);
                let _ = writeln!(out, "    {{ uint16_t ea = {ea_e}; uint8_t v=0; if (!guest_read8(mem, mem_len, {seg}, ea, &v)) {{ s->ax=ax; s->halted=1; s->error_code=2; return; }} v=(uint8_t)(~v); if (!guest_write8(mem, mem_len, {seg}, ea, v)) {{ s->ax=ax; s->halted=1; s->error_code=2; return; }} }}");
            }
            IrOp::IncReg16 { reg } => {
                let rv = match reg { crate::ir::Reg16::AX=>"ax", crate::ir::Reg16::CX=>"s->cx", crate::ir::Reg16::DX=>"s->dx", crate::ir::Reg16::BX=>"s->bx", crate::ir::Reg16::SP=>"s->sp", crate::ir::Reg16::BP=>"s->bp", crate::ir::Reg16::SI=>"s->si", crate::ir::Reg16::DI=>"s->di" };
                let store = match reg { crate::ir::Reg16::AX=>"ax=rr;", crate::ir::Reg16::CX=>"s->cx=rr;", crate::ir::Reg16::DX=>"s->dx=rr;", crate::ir::Reg16::BX=>"s->bx=rr;", crate::ir::Reg16::SP=>"s->sp=rr;", crate::ir::Reg16::BP=>"s->bp=rr;", crate::ir::Reg16::SI=>"s->si=rr;", crate::ir::Reg16::DI=>"s->di=rr;" };
                let _ = writeln!(out, "    {{ uint16_t a={rv}; uint16_t rr=(uint16_t)(a+1u); s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); s->of=(uint8_t)(a==0x7FFFu); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {store} }}");
            }
            IrOp::DecReg16 { reg } => {
                let rv = match reg { crate::ir::Reg16::AX=>"ax", crate::ir::Reg16::CX=>"s->cx", crate::ir::Reg16::DX=>"s->dx", crate::ir::Reg16::BX=>"s->bx", crate::ir::Reg16::SP=>"s->sp", crate::ir::Reg16::BP=>"s->bp", crate::ir::Reg16::SI=>"s->si", crate::ir::Reg16::DI=>"s->di" };
                let store = match reg { crate::ir::Reg16::AX=>"ax=rr;", crate::ir::Reg16::CX=>"s->cx=rr;", crate::ir::Reg16::DX=>"s->dx=rr;", crate::ir::Reg16::BX=>"s->bx=rr;", crate::ir::Reg16::SP=>"s->sp=rr;", crate::ir::Reg16::BP=>"s->bp=rr;", crate::ir::Reg16::SI=>"s->si=rr;", crate::ir::Reg16::DI=>"s->di=rr;" };
                let _ = writeln!(out, "    {{ uint16_t a={rv}; uint16_t rr=(uint16_t)(a-1u); s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); s->of=(uint8_t)(a==0x8000u); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {store} }}");
            }
            IrOp::IncReg8 { reg } => {
                let get = match reg { crate::ir::Reg8::AL=>"(uint8_t)(ax&0xFFu)".to_string(), crate::ir::Reg8::AH=>"((uint8_t)(ax>>8))".to_string(), crate::ir::Reg8::CL=>"(uint8_t)(s->cx&0xFFu)".to_string(), crate::ir::Reg8::CH=>"((uint8_t)(s->cx>>8))".to_string(), crate::ir::Reg8::DL=>"(uint8_t)(s->dx&0xFFu)".to_string(), crate::ir::Reg8::DH=>"((uint8_t)(s->dx>>8))".to_string(), crate::ir::Reg8::BL=>"(uint8_t)(s->bx&0xFFu)".to_string(), crate::ir::Reg8::BH=>"((uint8_t)(s->bx>>8))".to_string() };
                let store = match reg { crate::ir::Reg8::AL=>"ax=(uint16_t)((ax&0xFF00u)|rr);", crate::ir::Reg8::AH=>"ax=(uint16_t)((ax&0x00FFu)|((uint16_t)rr<<8));", crate::ir::Reg8::CL=>"s->cx=(uint16_t)((s->cx&0xFF00u)|rr);", crate::ir::Reg8::CH=>"s->cx=(uint16_t)((s->cx&0x00FFu)|((uint16_t)rr<<8));", crate::ir::Reg8::DL=>"s->dx=(uint16_t)((s->dx&0xFF00u)|rr);", crate::ir::Reg8::DH=>"s->dx=(uint16_t)((s->dx&0x00FFu)|((uint16_t)rr<<8));", crate::ir::Reg8::BL=>"s->bx=(uint16_t)((s->bx&0xFF00u)|rr);", crate::ir::Reg8::BH=>"s->bx=(uint16_t)((s->bx&0x00FFu)|((uint16_t)rr<<8));" };
                let _ = writeln!(out, "    {{ uint8_t a={get}; uint8_t rr=(uint8_t)(a+1u); s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); s->of=(uint8_t)(a==0x7Fu); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {store} }}");
            }
            IrOp::DecReg8 { reg } => {
                let get = match reg { crate::ir::Reg8::AL=>"(uint8_t)(ax&0xFFu)".to_string(), crate::ir::Reg8::AH=>"((uint8_t)(ax>>8))".to_string(), crate::ir::Reg8::CL=>"(uint8_t)(s->cx&0xFFu)".to_string(), crate::ir::Reg8::CH=>"((uint8_t)(s->cx>>8))".to_string(), crate::ir::Reg8::DL=>"(uint8_t)(s->dx&0xFFu)".to_string(), crate::ir::Reg8::DH=>"((uint8_t)(s->dx>>8))".to_string(), crate::ir::Reg8::BL=>"(uint8_t)(s->bx&0xFFu)".to_string(), crate::ir::Reg8::BH=>"((uint8_t)(s->bx>>8))".to_string() };
                let store = match reg { crate::ir::Reg8::AL=>"ax=(uint16_t)((ax&0xFF00u)|rr);", crate::ir::Reg8::AH=>"ax=(uint16_t)((ax&0x00FFu)|((uint16_t)rr<<8));", crate::ir::Reg8::CL=>"s->cx=(uint16_t)((s->cx&0xFF00u)|rr);", crate::ir::Reg8::CH=>"s->cx=(uint16_t)((s->cx&0x00FFu)|((uint16_t)rr<<8));", crate::ir::Reg8::DL=>"s->dx=(uint16_t)((s->dx&0xFF00u)|rr);", crate::ir::Reg8::DH=>"s->dx=(uint16_t)((s->dx&0x00FFu)|((uint16_t)rr<<8));", crate::ir::Reg8::BL=>"s->bx=(uint16_t)((s->bx&0xFF00u)|rr);", crate::ir::Reg8::BH=>"s->bx=(uint16_t)((s->bx&0x00FFu)|((uint16_t)rr<<8));" };
                let _ = writeln!(out, "    {{ uint8_t a={get}; uint8_t rr=(uint8_t)(a-1u); s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); s->of=(uint8_t)(a==0x80u); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {store} }}");
            }
            IrOp::IncEa16 { ea } => { let ea_e = ea_expr(ea); let seg = ea_seg(ea); let _ = writeln!(out, "    {{ uint16_t ea={ea_e}; uint16_t a=0; if(!guest_read16(mem,mem_len,{seg},ea,&a)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} uint16_t rr=(uint16_t)(a+1u); s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); s->of=(uint8_t)(a==0x7FFFu); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; if(!guest_write16(mem,mem_len,{seg},ea,rr)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} }}"); }
            IrOp::DecEa16 { ea } => { let ea_e = ea_expr(ea); let seg = ea_seg(ea); let _ = writeln!(out, "    {{ uint16_t ea={ea_e}; uint16_t a=0; if(!guest_read16(mem,mem_len,{seg},ea,&a)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} uint16_t rr=(uint16_t)(a-1u); s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); s->of=(uint8_t)(a==0x8000u); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; if(!guest_write16(mem,mem_len,{seg},ea,rr)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} }}"); }
            IrOp::IncEa8 { ea } => { let ea_e = ea_expr(ea); let seg = ea_seg(ea); let _ = writeln!(out, "    {{ uint16_t ea={ea_e}; uint8_t a=0; if(!guest_read8(mem,mem_len,{seg},ea,&a)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} uint8_t rr=(uint8_t)(a+1u); s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); s->of=(uint8_t)(a==0x7Fu); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; if(!guest_write8(mem,mem_len,{seg},ea,rr)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} }}"); }
            IrOp::DecEa8 { ea } => { let ea_e = ea_expr(ea); let seg = ea_seg(ea); let _ = writeln!(out, "    {{ uint16_t ea={ea_e}; uint8_t a=0; if(!guest_read8(mem,mem_len,{seg},ea,&a)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} uint8_t rr=(uint8_t)(a-1u); s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); s->of=(uint8_t)(a==0x80u); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; if(!guest_write8(mem,mem_len,{seg},ea,rr)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} }}"); }
            IrOp::PushEa16 { ea } => { let ea_e = ea_expr(ea); let seg = ea_seg(ea); let _ = writeln!(out, "    {{ uint16_t ea={ea_e}; uint16_t v=0; if(!guest_read16(mem,mem_len,{seg},ea,&v)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} if(!guest_push16(s,mem,mem_len,v)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} }}"); }
            IrOp::AluAxImm16 { op, imm } => {
                let rv = "ax";
                match *op {
                    0 => { let _ = writeln!(out, "    {{ uint16_t a={rv}; uint16_t b=0x{imm:04X}u; uint32_t r=(uint32_t)a+(uint32_t)b; uint16_t rr=(uint16_t)r; s->cf=(r>0xFFFFu); s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); s->of=(uint8_t)((((~(a^b))&(a^rr))&0x8000u)!=0); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; ax=rr; }}"); }
                    1 => { let _ = writeln!(out, "    {{ uint16_t a={rv}; uint16_t b=0x{imm:04X}u; uint16_t rr=(uint16_t)(a|b); s->cf=0; s->of=0; s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; ax=rr; }}"); }
                    2 => { let _ = writeln!(out, "    {{ uint16_t a={rv}; uint16_t b=0x{imm:04X}u; uint32_t r=(uint32_t)a+(uint32_t)b+(uint32_t)(s->cf?1:0); uint16_t rr=(uint16_t)r; s->cf=(r>0xFFFFu); s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); s->of=(uint8_t)((((~(a^b))&(a^rr))&0x8000u)!=0); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; ax=rr; }}"); }
                    3 => { let _ = writeln!(out, "    {{ uint16_t a={rv}; uint16_t b=0x{imm:04X}u; uint32_t borrow=(uint32_t)b+(uint32_t)(s->cf?1:0); uint32_t r=(uint32_t)a-borrow; uint16_t rr=(uint16_t)r; s->cf=(a<borrow); s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); s->of=(uint8_t)((((a^b)&(a^rr))&0x8000u)!=0); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; ax=rr; }}"); }
                    4 => { let _ = writeln!(out, "    {{ uint16_t a={rv}; uint16_t b=0x{imm:04X}u; uint16_t rr=(uint16_t)(a&b); s->cf=0; s->of=0; s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; ax=rr; }}"); }
                    5 => { let _ = writeln!(out, "    {{ uint16_t a={rv}; uint16_t b=0x{imm:04X}u; uint32_t r=(uint32_t)a-(uint32_t)b; uint16_t rr=(uint16_t)r; s->cf=(a < b); s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); s->of=(uint8_t)((((a^b)&(a^rr))&0x8000u)!=0); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; ax=rr; }}"); }
                    6 => { let _ = writeln!(out, "    {{ uint16_t a={rv}; uint16_t b=0x{imm:04X}u; uint16_t rr=(uint16_t)(a^b); s->cf=0; s->of=0; s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; ax=rr; }}"); }
                    7 => { let _ = writeln!(out, "    {{ uint16_t a={rv}; uint16_t b=0x{imm:04X}u; uint32_t r=(uint32_t)a-(uint32_t)b; uint16_t rr=(uint16_t)r; s->cf=(a<b); s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); s->of=(uint8_t)((((a^b)&(a^rr))&0x8000u)!=0); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; }}"); }
                    _ => { let _ = writeln!(out, "    s->ax=ax; s->halted=1; s->error_code=2; return; /* unsupported ALU AX,imm16 op */"); }
                }
            }
            IrOp::AluReg16Reg16 { op, dst, src } => {
                let dv = match dst { crate::ir::Reg16::AX=>"ax", crate::ir::Reg16::CX=>"s->cx", crate::ir::Reg16::DX=>"s->dx", crate::ir::Reg16::BX=>"s->bx", crate::ir::Reg16::SP=>"s->sp", crate::ir::Reg16::BP=>"s->bp", crate::ir::Reg16::SI=>"s->si", crate::ir::Reg16::DI=>"s->di" };
                let sv = match src { crate::ir::Reg16::AX=>"ax", crate::ir::Reg16::CX=>"s->cx", crate::ir::Reg16::DX=>"s->dx", crate::ir::Reg16::BX=>"s->bx", crate::ir::Reg16::SP=>"s->sp", crate::ir::Reg16::BP=>"s->bp", crate::ir::Reg16::SI=>"s->si", crate::ir::Reg16::DI=>"s->di" };
                let store = match dst { crate::ir::Reg16::AX=>"ax=rr;", crate::ir::Reg16::CX=>"s->cx=rr;", crate::ir::Reg16::DX=>"s->dx=rr;", crate::ir::Reg16::BX=>"s->bx=rr;", crate::ir::Reg16::SP=>"s->sp=rr;", crate::ir::Reg16::BP=>"s->bp=rr;", crate::ir::Reg16::SI=>"s->si=rr;", crate::ir::Reg16::DI=>"s->di=rr;" };
                let _ = writeln!(out, "    {{ uint16_t a={dv}; uint16_t b={sv};");
                match *op {
                    0 => { let _ = writeln!(out, "      uint32_t r=(uint32_t)a+(uint32_t)b; uint16_t rr=(uint16_t)r; s->cf=(r>0xFFFFu); s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); s->of=(uint8_t)((((~(a^b))&(a^rr))&0x8000u)!=0); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {store} }}"); }
                    1 => { let _ = writeln!(out, "      uint16_t rr=(uint16_t)(a|b); s->cf=0; s->of=0; s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {store} }}"); }
                    2 => { let _ = writeln!(out, "      uint32_t r=(uint32_t)a+(uint32_t)b+(uint32_t)(s->cf?1:0); uint16_t rr=(uint16_t)r; s->cf=(r>0xFFFFu); s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); s->of=(uint8_t)((((~(a^b))&(a^rr))&0x8000u)!=0); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {store} }}"); }
                    3 => { let _ = writeln!(out, "      uint32_t borrow=(uint32_t)b+(uint32_t)(s->cf?1:0); uint32_t r=(uint32_t)a-borrow; uint16_t rr=(uint16_t)r; s->cf=(a<borrow); s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); s->of=(uint8_t)((((a^b)&(a^rr))&0x8000u)!=0); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {store} }}"); }
                    4 => { let _ = writeln!(out, "      uint16_t rr=(uint16_t)(a&b); s->cf=0; s->of=0; s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {store} }}"); }
                    5 => { let _ = writeln!(out, "      uint32_t r=(uint32_t)a-(uint32_t)b; uint16_t rr=(uint16_t)r; s->cf=(a<b); s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); s->of=(uint8_t)((((a^b)&(a^rr))&0x8000u)!=0); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {store} }}"); }
                    6 => { let _ = writeln!(out, "      uint16_t rr=(uint16_t)(a^b); s->cf=0; s->of=0; s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {store} }}"); }
                    7 => { let _ = writeln!(out, "      uint32_t r=(uint32_t)a-(uint32_t)b; uint16_t rr=(uint16_t)r; s->cf=(a<b); s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); s->of=(uint8_t)((((a^b)&(a^rr))&0x8000u)!=0); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; }}"); }
                    _ => { let _ = writeln!(out, "      s->ax=ax; s->halted=1; s->error_code=2; return; }} /* unsupported ALU r16,r16 */"); }
                }
            }
            IrOp::AluReg16Ea16 { op, dst, ea } => {
                let ea_e = ea_expr(ea); let seg = ea_seg(ea);
                let dv = match dst { crate::ir::Reg16::AX=>"ax", crate::ir::Reg16::CX=>"s->cx", crate::ir::Reg16::DX=>"s->dx", crate::ir::Reg16::BX=>"s->bx", crate::ir::Reg16::SP=>"s->sp", crate::ir::Reg16::BP=>"s->bp", crate::ir::Reg16::SI=>"s->si", crate::ir::Reg16::DI=>"s->di" };
                let store = match dst { crate::ir::Reg16::AX=>"ax=rr;", crate::ir::Reg16::CX=>"s->cx=rr;", crate::ir::Reg16::DX=>"s->dx=rr;", crate::ir::Reg16::BX=>"s->bx=rr;", crate::ir::Reg16::SP=>"s->sp=rr;", crate::ir::Reg16::BP=>"s->bp=rr;", crate::ir::Reg16::SI=>"s->si=rr;", crate::ir::Reg16::DI=>"s->di=rr;" };
                let _ = writeln!(out, "    {{ uint16_t ea={ea_e}; uint16_t b=0; if(!guest_read16(mem,mem_len,{seg},ea,&b)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} uint16_t a={dv};");
                match *op {
                    0 => { let _ = writeln!(out, "      uint32_t r=(uint32_t)a+(uint32_t)b; uint16_t rr=(uint16_t)r; s->cf=(r>0xFFFFu); s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); s->of=(uint8_t)((((~(a^b))&(a^rr))&0x8000u)!=0); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {store} }}"); }
                    1 => { let _ = writeln!(out, "      uint16_t rr=(uint16_t)(a|b); s->cf=0; s->of=0; s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {store} }}"); }
                    2 => { let _ = writeln!(out, "      uint32_t r=(uint32_t)a+(uint32_t)b+(uint32_t)(s->cf?1:0); uint16_t rr=(uint16_t)r; s->cf=(r>0xFFFFu); s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); s->of=(uint8_t)((((~(a^b))&(a^rr))&0x8000u)!=0); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {store} }}"); }
                    3 => { let _ = writeln!(out, "      uint32_t borrow=(uint32_t)b+(uint32_t)(s->cf?1:0); uint32_t r=(uint32_t)a-borrow; uint16_t rr=(uint16_t)r; s->cf=(a<borrow); s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); s->of=(uint8_t)((((a^b)&(a^rr))&0x8000u)!=0); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {store} }}"); }
                    4 => { let _ = writeln!(out, "      uint16_t rr=(uint16_t)(a&b); s->cf=0; s->of=0; s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {store} }}"); }
                    5 => { let _ = writeln!(out, "      uint32_t r=(uint32_t)a-(uint32_t)b; uint16_t rr=(uint16_t)r; s->cf=(a<b); s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); s->of=(uint8_t)((((a^b)&(a^rr))&0x8000u)!=0); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {store} }}"); }
                    6 => { let _ = writeln!(out, "      uint16_t rr=(uint16_t)(a^b); s->cf=0; s->of=0; s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {store} }}"); }
                    7 => { let _ = writeln!(out, "      uint32_t r=(uint32_t)a-(uint32_t)b; uint16_t rr=(uint16_t)r; s->cf=(a<b); s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); s->of=(uint8_t)((((a^b)&(a^rr))&0x8000u)!=0); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; }}"); }
                    _ => { let _ = writeln!(out, "      s->ax=ax; s->halted=1; s->error_code=2; return; }} /* unsupported ALU r16,ea */"); }
                }
            }
            IrOp::AluAlImm8 { op, imm } => {
                let _ = writeln!(out, "    {{ uint8_t a=(uint8_t)(ax&0xFFu); uint8_t b=0x{imm:02X}u;");
                match *op {
                    0 => { let _ = writeln!(out, "      uint16_t r=(uint16_t)a+(uint16_t)b; uint8_t rr=(uint8_t)r; s->cf=(r>0xFFu); s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); s->of=(uint8_t)((((~(a^b))&(a^rr))&0x80u)!=0); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; ax=(uint16_t)((ax&0xFF00u)|rr); }}"); }
                    1 => { let _ = writeln!(out, "      uint8_t rr=(uint8_t)(a|b); s->cf=0; s->of=0; s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; ax=(uint16_t)((ax&0xFF00u)|rr); }}"); }
                    2 => { let _ = writeln!(out, "      uint16_t r=(uint16_t)a+(uint16_t)b+(uint16_t)(s->cf?1:0); uint8_t rr=(uint8_t)r; s->cf=(r>0xFFu); s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); s->of=(uint8_t)((((~(a^b))&(a^rr))&0x80u)!=0); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; ax=(uint16_t)((ax&0xFF00u)|rr); }}"); }
                    3 => { let _ = writeln!(out, "      uint16_t borrow=(uint16_t)b+(uint16_t)(s->cf?1:0); uint16_t r=(uint16_t)a-borrow; uint8_t rr=(uint8_t)r; s->cf=(a<borrow); s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); s->of=(uint8_t)((((a^b)&(a^rr))&0x80u)!=0); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; ax=(uint16_t)((ax&0xFF00u)|rr); }}"); }
                    4 => { let _ = writeln!(out, "      uint8_t rr=(uint8_t)(a&b); s->cf=0; s->of=0; s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; ax=(uint16_t)((ax&0xFF00u)|rr); }}"); }
                    5 => { let _ = writeln!(out, "      uint16_t r=(uint16_t)a-(uint16_t)b; uint8_t rr=(uint8_t)r; s->cf=(a<b); s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); s->of=(uint8_t)((((a^b)&(a^rr))&0x80u)!=0); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; ax=(uint16_t)((ax&0xFF00u)|rr); }}"); }
                    6 => { let _ = writeln!(out, "      uint8_t rr=(uint8_t)(a^b); s->cf=0; s->of=0; s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; ax=(uint16_t)((ax&0xFF00u)|rr); }}"); }
                    7 => { let _ = writeln!(out, "      uint16_t r=(uint16_t)a-(uint16_t)b; uint8_t rr=(uint8_t)r; s->cf=(a<b); s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); s->of=(uint8_t)((((a^b)&(a^rr))&0x80u)!=0); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; }}"); }
                    _ => { let _ = writeln!(out, "      s->ax=ax; s->halted=1; s->error_code=2; return; }} /* unsupported ALU AL,imm8 */"); }
                }
            }
            IrOp::AluReg8Reg8 { op, dst, src } => {
                let get = |r:&crate::ir::Reg8| match r { crate::ir::Reg8::AL=>"(uint8_t)(ax&0xFFu)".to_string(), crate::ir::Reg8::AH=>"((uint8_t)(ax>>8))".to_string(), crate::ir::Reg8::CL=>"(uint8_t)(s->cx&0xFFu)".to_string(), crate::ir::Reg8::CH=>"((uint8_t)(s->cx>>8))".to_string(), crate::ir::Reg8::DL=>"(uint8_t)(s->dx&0xFFu)".to_string(), crate::ir::Reg8::DH=>"((uint8_t)(s->dx>>8))".to_string(), crate::ir::Reg8::BL=>"(uint8_t)(s->bx&0xFFu)".to_string(), crate::ir::Reg8::BH=>"((uint8_t)(s->bx>>8))".to_string() };
                let store = |r:&crate::ir::Reg8| match r { crate::ir::Reg8::AL=>"ax=(uint16_t)((ax&0xFF00u)|rr);", crate::ir::Reg8::AH=>"ax=(uint16_t)((ax&0x00FFu)|((uint16_t)rr<<8));", crate::ir::Reg8::CL=>"s->cx=(uint16_t)((s->cx&0xFF00u)|rr);", crate::ir::Reg8::CH=>"s->cx=(uint16_t)((s->cx&0x00FFu)|((uint16_t)rr<<8));", crate::ir::Reg8::DL=>"s->dx=(uint16_t)((s->dx&0xFF00u)|rr);", crate::ir::Reg8::DH=>"s->dx=(uint16_t)((s->dx&0x00FFu)|((uint16_t)rr<<8));", crate::ir::Reg8::BL=>"s->bx=(uint16_t)((s->bx&0xFF00u)|rr);", crate::ir::Reg8::BH=>"s->bx=(uint16_t)((s->bx&0x00FFu)|((uint16_t)rr<<8));" };
                let a=get(dst); let b=get(src); let st=store(dst);
                let _ = writeln!(out, "    {{ uint8_t a={a}; uint8_t b={b};");
                match *op {
                    0 => { let _ = writeln!(out, "      uint16_t r=(uint16_t)a+(uint16_t)b; uint8_t rr=(uint8_t)r; s->cf=(r>0xFFu); s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); s->of=(uint8_t)((((~(a^b))&(a^rr))&0x80u)!=0); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {st} }}"); }
                    1 => { let _ = writeln!(out, "      uint8_t rr=(uint8_t)(a|b); s->cf=0; s->of=0; s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {st} }}"); }
                    4 => { let _ = writeln!(out, "      uint8_t rr=(uint8_t)(a&b); s->cf=0; s->of=0; s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {st} }}"); }
                    5 => { let _ = writeln!(out, "      uint16_t r=(uint16_t)a-(uint16_t)b; uint8_t rr=(uint8_t)r; s->cf=(a<b); s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); s->of=(uint8_t)((((a^b)&(a^rr))&0x80u)!=0); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {st} }}"); }
                    6 => { let _ = writeln!(out, "      uint8_t rr=(uint8_t)(a^b); s->cf=0; s->of=0; s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {st} }}"); }
                    7 => { let _ = writeln!(out, "      uint16_t r=(uint16_t)a-(uint16_t)b; uint8_t rr=(uint8_t)r; s->cf=(a<b); s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); s->of=(uint8_t)((((a^b)&(a^rr))&0x80u)!=0); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; }}"); }
                    _ => { let _ = writeln!(out, "      s->ax=ax; s->halted=1; s->error_code=2; return; }} /* unsupported ALU r8,r8 */"); }
                }
            }
            IrOp::AluReg8Ea8 { op, dst, ea } => {
                let ea_e = ea_expr(ea); let seg = ea_seg(ea);
                let get = |r:&crate::ir::Reg8| match r { crate::ir::Reg8::AL=>"(uint8_t)(ax&0xFFu)".to_string(), crate::ir::Reg8::AH=>"((uint8_t)(ax>>8))".to_string(), crate::ir::Reg8::CL=>"(uint8_t)(s->cx&0xFFu)".to_string(), crate::ir::Reg8::CH=>"((uint8_t)(s->cx>>8))".to_string(), crate::ir::Reg8::DL=>"(uint8_t)(s->dx&0xFFu)".to_string(), crate::ir::Reg8::DH=>"((uint8_t)(s->dx>>8))".to_string(), crate::ir::Reg8::BL=>"(uint8_t)(s->bx&0xFFu)".to_string(), crate::ir::Reg8::BH=>"((uint8_t)(s->bx>>8))".to_string() };
                let store = |r:&crate::ir::Reg8| match r { crate::ir::Reg8::AL=>"ax=(uint16_t)((ax&0xFF00u)|rr);", crate::ir::Reg8::AH=>"ax=(uint16_t)((ax&0x00FFu)|((uint16_t)rr<<8));", crate::ir::Reg8::CL=>"s->cx=(uint16_t)((s->cx&0xFF00u)|rr);", crate::ir::Reg8::CH=>"s->cx=(uint16_t)((s->cx&0x00FFu)|((uint16_t)rr<<8));", crate::ir::Reg8::DL=>"s->dx=(uint16_t)((s->dx&0xFF00u)|rr);", crate::ir::Reg8::DH=>"s->dx=(uint16_t)((s->dx&0x00FFu)|((uint16_t)rr<<8));", crate::ir::Reg8::BL=>"s->bx=(uint16_t)((s->bx&0xFF00u)|rr);", crate::ir::Reg8::BH=>"s->bx=(uint16_t)((s->bx&0x00FFu)|((uint16_t)rr<<8));" };
                let a=get(dst); let st=store(dst);
                let _ = writeln!(out, "    {{ uint16_t ea={ea_e}; uint8_t b=0; if(!guest_read8(mem,mem_len,{seg},ea,&b)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} uint8_t a={a};");
                match *op { 0=>{let _=writeln!(out,"      uint16_t r=(uint16_t)a+(uint16_t)b; uint8_t rr=(uint8_t)r; s->cf=(r>0xFFu); s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); s->of=(uint8_t)((((~(a^b))&(a^rr))&0x80u)!=0); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {st} }}");}
                    1=>{let _=writeln!(out,"      uint8_t rr=(uint8_t)(a|b); s->cf=0; s->of=0; s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {st} }}");}
                    2=>{let _=writeln!(out,"      uint16_t r=(uint16_t)a+(uint16_t)b+(uint16_t)(s->cf?1:0); uint8_t rr=(uint8_t)r; s->cf=(r>0xFFu); s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); s->of=(uint8_t)((((~(a^b))&(a^rr))&0x80u)!=0); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {st} }}");}
                    3=>{let _=writeln!(out,"      uint16_t borrow=(uint16_t)b+(uint16_t)(s->cf?1:0); uint16_t r=(uint16_t)a-borrow; uint8_t rr=(uint8_t)r; s->cf=(a<borrow); s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); s->of=(uint8_t)((((a^b)&(a^rr))&0x80u)!=0); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {st} }}");}
                    4=>{let _=writeln!(out,"      uint8_t rr=(uint8_t)(a&b); s->cf=0; s->of=0; s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {st} }}");}
                    5=>{let _=writeln!(out,"      uint16_t r=(uint16_t)a-(uint16_t)b; uint8_t rr=(uint8_t)r; s->cf=(a<b); s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); s->of=(uint8_t)((((a^b)&(a^rr))&0x80u)!=0); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {st} }}");}
                    6=>{let _=writeln!(out,"      uint8_t rr=(uint8_t)(a^b); s->cf=0; s->of=0; s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {st} }}");}
                    7=>{let _=writeln!(out,"      uint16_t r=(uint16_t)a-(uint16_t)b; uint8_t rr=(uint8_t)r; s->cf=(a<b); s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); s->of=(uint8_t)((((a^b)&(a^rr))&0x80u)!=0); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; }}");}
                    _=>{let _=writeln!(out,"      s->ax=ax; s->halted=1; s->error_code=2; return; }} /* unsupported ALU r8,ea8 */");}
                }
            }
            IrOp::AluEa8Reg8 { op, ea, src } => {
                let ea_e = ea_expr(ea); let seg = ea_seg(ea);
                let get = |r:&crate::ir::Reg8| match r { crate::ir::Reg8::AL=>"(uint8_t)(ax&0xFFu)".to_string(), crate::ir::Reg8::AH=>"((uint8_t)(ax>>8))".to_string(), crate::ir::Reg8::CL=>"(uint8_t)(s->cx&0xFFu)".to_string(), crate::ir::Reg8::CH=>"((uint8_t)(s->cx>>8))".to_string(), crate::ir::Reg8::DL=>"(uint8_t)(s->dx&0xFFu)".to_string(), crate::ir::Reg8::DH=>"((uint8_t)(s->dx>>8))".to_string(), crate::ir::Reg8::BL=>"(uint8_t)(s->bx&0xFFu)".to_string(), crate::ir::Reg8::BH=>"((uint8_t)(s->bx>>8))".to_string() };
                let b=get(src);
                let _ = writeln!(out, "    {{ uint16_t ea={ea_e}; uint8_t a=0; if(!guest_read8(mem,mem_len,{seg},ea,&a)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} uint8_t b={b};");
                match *op { 0=>{let _=writeln!(out,"      uint16_t r=(uint16_t)a+(uint16_t)b; uint8_t rr=(uint8_t)r; s->cf=(r>0xFFu); s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); s->of=(uint8_t)((((~(a^b))&(a^rr))&0x80u)!=0); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; if(!guest_write8(mem,mem_len,{seg},ea,rr)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} }}");}
                    1=>{let _=writeln!(out,"      uint8_t rr=(uint8_t)(a|b); s->cf=0; s->of=0; s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; if(!guest_write8(mem,mem_len,{seg},ea,rr)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} }}");}
                    4=>{let _=writeln!(out,"      uint8_t rr=(uint8_t)(a&b); s->cf=0; s->of=0; s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; if(!guest_write8(mem,mem_len,{seg},ea,rr)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} }}");}
                    5=>{let _=writeln!(out,"      uint16_t r=(uint16_t)a-(uint16_t)b; uint8_t rr=(uint8_t)r; s->cf=(a<b); s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); s->of=(uint8_t)((((a^b)&(a^rr))&0x80u)!=0); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; if(!guest_write8(mem,mem_len,{seg},ea,rr)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} }}");}
                    6=>{let _=writeln!(out,"      uint8_t rr=(uint8_t)(a^b); s->cf=0; s->of=0; s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; if(!guest_write8(mem,mem_len,{seg},ea,rr)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} }}");}
                    7=>{let _=writeln!(out,"      uint16_t r=(uint16_t)a-(uint16_t)b; uint8_t rr=(uint8_t)r; s->cf=(a<b); s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); s->of=(uint8_t)((((a^b)&(a^rr))&0x80u)!=0); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; }}");}
                    _=>{let _=writeln!(out,"      s->ax=ax; s->halted=1; s->error_code=2; return; }} /* unsupported ALU ea8,r8 */");}
                }
            }
            IrOp::AluEa16Reg16 { op, ea, src } => {
                let ea_e = ea_expr(ea); let seg = ea_seg(ea);
                let sv = match src { crate::ir::Reg16::AX=>"ax", crate::ir::Reg16::CX=>"s->cx", crate::ir::Reg16::DX=>"s->dx", crate::ir::Reg16::BX=>"s->bx", crate::ir::Reg16::SP=>"s->sp", crate::ir::Reg16::BP=>"s->bp", crate::ir::Reg16::SI=>"s->si", crate::ir::Reg16::DI=>"s->di" };
                let _ = writeln!(out, "    {{ uint16_t ea={ea_e}; uint16_t a=0; if(!guest_read16(mem,mem_len,{seg},ea,&a)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} uint16_t b={sv};");
                match *op {
                    0 => { let _ = writeln!(out, "      uint32_t r=(uint32_t)a+(uint32_t)b; uint16_t rr=(uint16_t)r; s->cf=(r>0xFFFFu); s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); s->of=(uint8_t)((((~(a^b))&(a^rr))&0x8000u)!=0); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; if(!guest_write16(mem,mem_len,{seg},ea,rr)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} }}"); }
                    1 => { let _ = writeln!(out, "      uint16_t rr=(uint16_t)(a|b); s->cf=0; s->of=0; s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; if(!guest_write16(mem,mem_len,{seg},ea,rr)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} }}"); }
                    4 => { let _ = writeln!(out, "      uint16_t rr=(uint16_t)(a&b); s->cf=0; s->of=0; s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; if(!guest_write16(mem,mem_len,{seg},ea,rr)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} }}"); }
                    5 => { let _ = writeln!(out, "      uint32_t r=(uint32_t)a-(uint32_t)b; uint16_t rr=(uint16_t)r; s->cf=(a<b); s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); s->of=(uint8_t)((((a^b)&(a^rr))&0x8000u)!=0); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; if(!guest_write16(mem,mem_len,{seg},ea,rr)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} }}"); }
                    6 => { let _ = writeln!(out, "      uint16_t rr=(uint16_t)(a^b); s->cf=0; s->of=0; s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; if(!guest_write16(mem,mem_len,{seg},ea,rr)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} }}"); }
                    7 => { let _ = writeln!(out, "      uint32_t r=(uint32_t)a-(uint32_t)b; uint16_t rr=(uint16_t)r; s->cf=(a<b); s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); s->of=(uint8_t)((((a^b)&(a^rr))&0x8000u)!=0); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; }}"); }
                    _ => { let _ = writeln!(out, "      s->ax=ax; s->halted=1; s->error_code=2; return; }} /* unsupported ALU ea,r16 */"); }
                }
            }
            IrOp::IntImm8 { imm } => {
                let _ = writeln!(out, "    // INT 0x{imm:02X} (hook; fail-closed if unhandled). Sync AX/state in+out for handler.");
                out.push_str("    guest_irq_instruction_retired(s);\n");
                let _ = writeln!(out, "    {{ s->ax=ax; int _ih = guest_int(s, mem, (uint32_t)mem_len, 0x{imm:02X}u); ax=s->ax; if (!_ih) {{ s->halted=1; s->error_code=0x00CD; return; }} if (s->halted) {{ s->ax=ax; return; }} }}");
                let next = ins.source_offset.wrapping_add(ins.source_len);
                let _ = writeln!(out, "    goto loc_{next:04X};");
                continue;
            }
            IrOp::CallFarConst { target_offset, return_offset, seg, off } => {
                let _ = writeln!(out, "    /* BLOCKED: constant CALL FAR {seg:04X}:{off:04X} (linear 0x{target_offset:04X}, return 0x{return_offset:04X}) */");
                out.push_str("    guest_irq_instruction_retired(s);\n");
                out.push_str("    s->ax=ax; s->halted=1; s->error_code=1; return;\n");
                continue;
            }
            IrOp::CallFar { off, seg } => { let _ = writeln!(out, "    // CALL FAR {seg:04X}:{off:04X} not modeled"); out.push_str("    s->ax=ax; s->halted=1; s->error_code=0x009A; return;\n"); continue; }
            IrOp::RetFar => { out.push_str("    // RETF not modeled\n    s->ax=ax; s->halted=1; s->error_code=0x00CB; return;\n"); continue; }
            IrOp::Iret => { out.push_str("    // IRET not modeled\n    s->ax=ax; s->halted=1; s->error_code=0x00CF; return;\n"); continue; }
            IrOp::Cld => { out.push_str("    s->df = 0;\n"); }
            IrOp::Std => { out.push_str("    s->df = 1;\n"); }
            IrOp::LeaReg16Ea { dst, ea } => {
                let ea_e = ea_expr(ea);
                let set = match dst { crate::ir::Reg16::AX=>"ax = ea;", crate::ir::Reg16::CX=>"s->cx = ea;", crate::ir::Reg16::DX=>"s->dx = ea;", crate::ir::Reg16::BX=>"s->bx = ea;", crate::ir::Reg16::SP=>"s->sp = ea;", crate::ir::Reg16::BP=>"s->bp = ea;", crate::ir::Reg16::SI=>"s->si = ea;", crate::ir::Reg16::DI=>"s->di = ea;" };
                let _ = writeln!(out, "    {{ uint16_t ea = {ea_e}; {set} }}");
            }
            IrOp::StringOp { name } => {
                let _ = writeln!(out, "    // {name} not modeled (DF/ES:DI/DS:SI not wired)");
                out.push_str("    s->ax=ax; s->halted=1; s->error_code=0x00A4; return;\n");
                continue;
            }
            IrOp::Stos { w, rep } => {
                let step: i32 = if *w { 2 } else { 1 };
                let rep_open = if *rep { "while (s->cx != 0) { " } else { "{" };
                let rep_close = if *rep { " s->cx--; }" } else { "}" };
                if *w {
                    let _ = writeln!(out, "    {rep_open}if(!guest_write16(mem,mem_len,s->es,s->di,ax)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} s->di = (uint16_t)(s->di + (s->df ? (uint16_t)(-{step}) : (uint16_t){step}));{rep_close}");
                } else {
                    let _ = writeln!(out, "    {rep_open}if(!guest_write8(mem,mem_len,s->es,s->di,(uint8_t)(ax&0xFFu))){{s->ax=ax;s->halted=1;s->error_code=2;return;}} s->di = (uint16_t)(s->di + (s->df ? (uint16_t)(-{step}) : (uint16_t){step}));{rep_close}");
                }
            }
            IrOp::Lods { w, rep } => {
                let step: i32 = if *w { 2 } else { 1 };
                let rep_open = if *rep { "while (s->cx != 0) { " } else { "{" };
                let rep_close = if *rep { " s->cx--; }" } else { "}" };
                if *w {
                    let _ = writeln!(out, "    {rep_open}uint16_t v=0; if(!guest_read16(mem,mem_len,s->ds,s->si,&v)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} ax=v; s->si = (uint16_t)(s->si + (s->df ? (uint16_t)(-{step}) : (uint16_t){step}));{rep_close}");
                } else {
                    let _ = writeln!(out, "    {rep_open}uint8_t v=0; if(!guest_read8(mem,mem_len,s->ds,s->si,&v)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} ax=(uint16_t)((ax&0xFF00u)|v); s->si = (uint16_t)(s->si + (s->df ? (uint16_t)(-{step}) : (uint16_t){step}));{rep_close}");
                }
            }
            IrOp::Movs { w, rep } => {
                let step: i32 = if *w { 2 } else { 1 };
                let rep_open = if *rep { "while (s->cx != 0) { " } else { "{" };
                let rep_close = if *rep { " s->cx--; }" } else { "}" };
                if *w {
                    let _ = writeln!(out, "    {rep_open}uint16_t v=0; if(!guest_read16(mem,mem_len,s->ds,s->si,&v)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} if(!guest_write16(mem,mem_len,s->es,s->di,v)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} uint16_t st=(uint16_t)(s->df ? (uint16_t)(-{step}) : (uint16_t){step}); s->si=(uint16_t)(s->si+st); s->di=(uint16_t)(s->di+st);{rep_close}");
                } else {
                    let _ = writeln!(out, "    {rep_open}uint8_t v=0; if(!guest_read8(mem,mem_len,s->ds,s->si,&v)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} if(!guest_write8(mem,mem_len,s->es,s->di,v)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} uint16_t st=(uint16_t)(s->df ? (uint16_t)(-{step}) : (uint16_t){step}); s->si=(uint16_t)(s->si+st); s->di=(uint16_t)(s->di+st);{rep_close}");
                }
            }
            IrOp::Scas { w, rep } => {
                let step: i32 = if *w { 2 } else { 1 };
                let rep_open = if *rep { "while (s->cx != 0) { " } else { "{" };
                let rep_close = if *rep { " s->cx--; }" } else { "}" };
                if *w {
                    let _ = writeln!(out, "    {rep_open}uint16_t v=0; if(!guest_read16(mem,mem_len,s->es,s->di,&v)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} uint16_t a=ax; uint32_t r=(uint32_t)a-(uint32_t)v; uint16_t rr=(uint16_t)r; s->cf=(a<v); s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); s->of=(uint8_t)((((a^v)&(a^rr))&0x8000u)!=0); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; s->di=(uint16_t)(s->di + (s->df ? (uint16_t)(-{step}) : (uint16_t){step}));{rep_close}");
                } else {
                    let _ = writeln!(out, "    {rep_open}uint8_t v=0; if(!guest_read8(mem,mem_len,s->es,s->di,&v)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} uint8_t a=(uint8_t)(ax&0xFFu); uint16_t r=(uint16_t)a-(uint16_t)v; uint8_t rr=(uint8_t)r; s->cf=(a<v); s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); s->of=(uint8_t)((((a^v)&(a^rr))&0x80u)!=0); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; s->di=(uint16_t)(s->di + (s->df ? (uint16_t)(-{step}) : (uint16_t){step}));{rep_close}");
                }
            }
            IrOp::Cmps { w, rep } => {
                let step: i32 = if *w { 2 } else { 1 };
                let rep_open = if *rep { "while (s->cx != 0) { " } else { "{" };
                let rep_close = if *rep { " s->cx--; }" } else { "}" };
                if *w {
                    let _ = writeln!(out, "    {rep_open}uint16_t a=0,b=0; if(!guest_read16(mem,mem_len,s->ds,s->si,&a)||!guest_read16(mem,mem_len,s->es,s->di,&b)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} uint32_t r=(uint32_t)a-(uint32_t)b; uint16_t rr=(uint16_t)r; s->cf=(a<b); s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); s->of=(uint8_t)((((a^b)&(a^rr))&0x8000u)!=0); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; uint16_t st=(uint16_t)(s->df ? (uint16_t)(-{step}) : (uint16_t){step}); s->si=(uint16_t)(s->si+st); s->di=(uint16_t)(s->di+st);{rep_close}");
                } else {
                    let _ = writeln!(out, "    {rep_open}uint8_t a=0,b=0; if(!guest_read8(mem,mem_len,s->ds,s->si,&a)||!guest_read8(mem,mem_len,s->es,s->di,&b)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} uint16_t r=(uint16_t)a-(uint16_t)b; uint8_t rr=(uint8_t)r; s->cf=(a<b); s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); s->of=(uint8_t)((((a^b)&(a^rr))&0x80u)!=0); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; uint16_t st=(uint16_t)(s->df ? (uint16_t)(-{step}) : (uint16_t){step}); s->si=(uint16_t)(s->si+st); s->di=(uint16_t)(s->di+st);{rep_close}");
                }
            }
            IrOp::Les { dst, ea } => {
                let ea_e = ea_expr(ea); let seg = ea_seg(ea);
                let set = match dst { crate::ir::Reg16::AX=>"ax", crate::ir::Reg16::CX=>"s->cx", crate::ir::Reg16::DX=>"s->dx", crate::ir::Reg16::BX=>"s->bx", crate::ir::Reg16::SP=>"s->sp", crate::ir::Reg16::BP=>"s->bp", crate::ir::Reg16::SI=>"s->si", crate::ir::Reg16::DI=>"s->di" };
                let _ = writeln!(out, "    {{ uint16_t off=0,segv=0; uint16_t ea={ea_e}; if(!guest_read16(mem,mem_len,{seg},ea,&off)||!guest_read16(mem,mem_len,{seg},(uint16_t)(ea+2),&segv)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} {set}=off; s->es=segv; }}");
            }
            IrOp::Lds { dst, ea } => {
                let ea_e = ea_expr(ea); let seg = ea_seg(ea);
                let set = match dst { crate::ir::Reg16::AX=>"ax", crate::ir::Reg16::CX=>"s->cx", crate::ir::Reg16::DX=>"s->dx", crate::ir::Reg16::BX=>"s->bx", crate::ir::Reg16::SP=>"s->sp", crate::ir::Reg16::BP=>"s->bp", crate::ir::Reg16::SI=>"s->si", crate::ir::Reg16::DI=>"s->di" };
                let _ = writeln!(out, "    {{ uint16_t off=0,segv=0; uint16_t ea={ea_e}; if(!guest_read16(mem,mem_len,{seg},ea,&off)||!guest_read16(mem,mem_len,{seg},(uint16_t)(ea+2),&segv)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} {set}=off; s->ds=segv; }}");
            }
            IrOp::ImulRegRegImm16 { dst, src, imm } => {
                let sv = match src { crate::ir::Reg16::AX=>"ax", crate::ir::Reg16::CX=>"s->cx", crate::ir::Reg16::DX=>"s->dx", crate::ir::Reg16::BX=>"s->bx", crate::ir::Reg16::SP=>"s->sp", crate::ir::Reg16::BP=>"s->bp", crate::ir::Reg16::SI=>"s->si", crate::ir::Reg16::DI=>"s->di" };
                let dv = match dst { crate::ir::Reg16::AX=>"ax", crate::ir::Reg16::CX=>"s->cx", crate::ir::Reg16::DX=>"s->dx", crate::ir::Reg16::BX=>"s->bx", crate::ir::Reg16::SP=>"s->sp", crate::ir::Reg16::BP=>"s->bp", crate::ir::Reg16::SI=>"s->si", crate::ir::Reg16::DI=>"s->di" };
                let _ = writeln!(out, "    {{ int32_t r=(int32_t)(int16_t)({sv})*(int32_t)(int16_t)0x{imm:04X}u; uint16_t lo=(uint16_t)r; {dv}=lo; s->cf=!((r>=-32768)&&(r<=32767)); s->of=s->cf; s->af_defined=0; }}");
            }
            IrOp::ImulRegEaImm16 { dst, ea, imm } => {
                let ea_e = ea_expr(ea); let seg = ea_seg(ea);
                let dv = match dst { crate::ir::Reg16::AX=>"ax", crate::ir::Reg16::CX=>"s->cx", crate::ir::Reg16::DX=>"s->dx", crate::ir::Reg16::BX=>"s->bx", crate::ir::Reg16::SP=>"s->sp", crate::ir::Reg16::BP=>"s->bp", crate::ir::Reg16::SI=>"s->si", crate::ir::Reg16::DI=>"s->di" };
                let _ = writeln!(out, "    {{ uint16_t sv=0; uint16_t ea={ea_e}; if(!guest_read16(mem,mem_len,{seg},ea,&sv)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} int32_t r=(int32_t)(int16_t)sv*(int32_t)(int16_t)0x{imm:04X}u; uint16_t lo=(uint16_t)r; {dv}=lo; s->cf=!((r>=-32768)&&(r<=32767)); s->of=s->cf; s->af_defined=0; }}");
            }
            IrOp::Cbw => { out.push_str("    ax = (uint16_t)(int16_t)(int8_t)(uint8_t)(ax & 0xFFu);\n"); }
            IrOp::Cwd => { out.push_str("    s->dx = (ax & 0x8000u) ? 0xFFFFu : 0x0000u;\n"); }
            IrOp::XchgReg16Reg16 { dst, src } => {
                let get = |r:&crate::ir::Reg16| match r { crate::ir::Reg16::AX=>"ax", crate::ir::Reg16::CX=>"s->cx", crate::ir::Reg16::DX=>"s->dx", crate::ir::Reg16::BX=>"s->bx", crate::ir::Reg16::SP=>"s->sp", crate::ir::Reg16::BP=>"s->bp", crate::ir::Reg16::SI=>"s->si", crate::ir::Reg16::DI=>"s->di" };
                let d=get(dst); let sreg=get(src);
                let _ = writeln!(out, "    {{ uint16_t t={d}; {d}={sreg}; {sreg}=t; }}");
            }
            IrOp::XchgEa16Reg16 { ea, reg } => {
                let ea_e = ea_expr(ea); let seg = ea_seg(ea);
                let rname = match reg { crate::ir::Reg16::AX=>"ax", crate::ir::Reg16::CX=>"s->cx", crate::ir::Reg16::DX=>"s->dx", crate::ir::Reg16::BX=>"s->bx", crate::ir::Reg16::SP=>"s->sp", crate::ir::Reg16::BP=>"s->bp", crate::ir::Reg16::SI=>"s->si", crate::ir::Reg16::DI=>"s->di" };
                let _ = writeln!(out, "    {{ uint16_t ea={ea_e}; uint16_t m=0; if(!guest_read16(mem,mem_len,{seg},ea,&m)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} uint16_t t={rname}; {rname}=m; if(!guest_write16(mem,mem_len,{seg},ea,t)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} }}");
            }
            IrOp::Lahf => {
                out.push_str("    { uint8_t ah=(uint8_t)((s->cf?1:0)|(1u<<1)|(s->pf?1u<<2:0)|((s->af_defined && s->af)?1u<<4:0)|(s->zf?1u<<6:0)|(s->sf?1u<<7:0)); ax=(uint16_t)((ax&0x00FFu)|((uint16_t)ah<<8)); }\n");
            }
            IrOp::Sahf => {
                out.push_str("    { uint8_t ah=(uint8_t)(ax>>8); s->cf=(uint8_t)(ah&1u); s->pf=(uint8_t)((ah>>2)&1u); s->af=(uint8_t)((ah>>4)&1u); s->af_defined=1; s->zf=(uint8_t)((ah>>6)&1u); s->sf=(uint8_t)((ah>>7)&1u); }\n");
            }
            IrOp::Cmc => { out.push_str("    s->cf = (uint8_t)(!s->cf);\n"); }
            IrOp::Xlat => {
                out.push_str("    { uint16_t ea=(uint16_t)(s->bx + (uint16_t)(ax&0xFFu)); uint8_t v=0; if(!guest_read8(mem,mem_len,s->ds,ea,&v)){s->ax=ax;s->halted=1;s->error_code=2;return;} ax=(uint16_t)((ax&0xFF00u)|v); }\n");
            }
            IrOp::Leave => {
                out.push_str("    s->sp = s->bp; { uint16_t v=0; if(!guest_read16(mem,mem_len,s->ss,s->sp,&v)){s->ax=ax;s->halted=1;s->error_code=2;return;} s->bp=v; s->sp=(uint16_t)(s->sp+2); }\n");
            }
            IrOp::Pushf => {
                out.push_str("    { uint16_t f=0x0002u; if(s->cf) f|=0x0001u; if(s->pf) f|=0x0004u; if(s->af_defined && s->af) f|=0x0010u; if(s->zf) f|=0x0040u; if(s->sf) f|=0x0080u; if(s->iflag) f|=0x0200u; if(s->df) f|=0x0400u; if(s->of) f|=0x0800u; s->sp=(uint16_t)(s->sp-2); if(!guest_write16(mem,mem_len,s->ss,s->sp,f)){s->ax=ax;s->halted=1;s->error_code=2;return;} }\n");
            }
            IrOp::Popf => {
                out.push_str("    { uint16_t f=0; if(!guest_read16(mem,mem_len,s->ss,s->sp,&f)){s->ax=ax;s->halted=1;s->error_code=2;return;} s->sp=(uint16_t)(s->sp+2); s->cf=(uint8_t)(f&1u); s->pf=(uint8_t)((f>>2)&1u); s->af=(uint8_t)((f>>4)&1u); s->af_defined=1; s->zf=(uint8_t)((f>>6)&1u); s->sf=(uint8_t)((f>>7)&1u); s->iflag=(uint8_t)((f>>9)&1u); s->df=(uint8_t)((f>>10)&1u); s->of=(uint8_t)((f>>11)&1u); }\n");
            }
            IrOp::Pusha => {
                out.push_str("    { uint16_t sp0=s->sp; uint16_t vals[8]; vals[0]=ax; vals[1]=s->cx; vals[2]=s->dx; vals[3]=s->bx; vals[4]=sp0; vals[5]=s->bp; vals[6]=s->si; vals[7]=s->di; for(int i=0;i<8;i++){ s->sp=(uint16_t)(s->sp-2); if(!guest_write16(mem,mem_len,s->ss,s->sp,vals[i])){s->ax=ax;s->halted=1;s->error_code=2;return;} } }\n");
            }
            IrOp::Popa => {
                out.push_str("    { uint16_t v=0; if(!guest_read16(mem,mem_len,s->ss,s->sp,&v)){s->ax=ax;s->halted=1;s->error_code=2;return;} s->di=v; s->sp+=2; if(!guest_read16(mem,mem_len,s->ss,s->sp,&v)){s->ax=ax;s->halted=1;s->error_code=2;return;} s->si=v; s->sp+=2; if(!guest_read16(mem,mem_len,s->ss,s->sp,&v)){s->ax=ax;s->halted=1;s->error_code=2;return;} s->bp=v; s->sp+=2; s->sp+=2; /* skip SP */ if(!guest_read16(mem,mem_len,s->ss,s->sp,&v)){s->ax=ax;s->halted=1;s->error_code=2;return;} s->bx=v; s->sp+=2; if(!guest_read16(mem,mem_len,s->ss,s->sp,&v)){s->ax=ax;s->halted=1;s->error_code=2;return;} s->dx=v; s->sp+=2; if(!guest_read16(mem,mem_len,s->ss,s->sp,&v)){s->ax=ax;s->halted=1;s->error_code=2;return;} s->cx=v; s->sp+=2; if(!guest_read16(mem,mem_len,s->ss,s->sp,&v)){s->ax=ax;s->halted=1;s->error_code=2;return;} ax=v; s->sp+=2; }\n");
            }
            IrOp::Wait => { out.push_str("    // WAIT/FWAIT not modeled\n    s->ax=ax; s->halted=1; s->error_code=0x009B; return;\n"); continue; }
            IrOp::Hlt => { out.push_str("    // HLT\n    s->ax=ax; s->halted=1; s->error_code=0x00F4; return;\n"); continue; }
            IrOp::Aam { imm } => {
                let _ = writeln!(out, "    {{ uint8_t base=0x{imm:02X}u; if(base==0){{s->ax=ax;s->halted=1;s->error_code=0x00DE;return;}} uint8_t al=(uint8_t)(ax&0xFFu); uint8_t ah=(uint8_t)(al/base); uint8_t al2=(uint8_t)(al%base); ax=(uint16_t)(((uint16_t)ah<<8)|al2); s->zf=(al2==0); s->sf=(uint8_t)(al2>>7); uint8_t p=al2; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; }}");
            }
            IrOp::Aad { imm } => {
                let _ = writeln!(out, "    {{ uint8_t base=0x{imm:02X}u; uint8_t al=(uint8_t)((uint8_t)(ax&0xFFu) + (uint8_t)(((uint8_t)(ax>>8))*base)); ax=(uint16_t)al; s->zf=(al==0); s->sf=(uint8_t)(al>>7); uint8_t p=al; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; }}");
            }
            IrOp::ImulRegReg16 { dst, src } => {
                let sv = match src { crate::ir::Reg16::AX=>"ax", crate::ir::Reg16::CX=>"s->cx", crate::ir::Reg16::DX=>"s->dx", crate::ir::Reg16::BX=>"s->bx", crate::ir::Reg16::SP=>"s->sp", crate::ir::Reg16::BP=>"s->bp", crate::ir::Reg16::SI=>"s->si", crate::ir::Reg16::DI=>"s->di" };
                let dv = match dst { crate::ir::Reg16::AX=>"ax", crate::ir::Reg16::CX=>"s->cx", crate::ir::Reg16::DX=>"s->dx", crate::ir::Reg16::BX=>"s->bx", crate::ir::Reg16::SP=>"s->sp", crate::ir::Reg16::BP=>"s->bp", crate::ir::Reg16::SI=>"s->si", crate::ir::Reg16::DI=>"s->di" };
                let _ = writeln!(out, "    {{ int32_t r=(int32_t)(int16_t)({dv})*(int32_t)(int16_t)({sv}); {dv}=(uint16_t)r; s->cf=!((r>=-32768)&&(r<=32767)); s->of=s->cf; s->af_defined=0; }}");
            }
            IrOp::ImulRegEa16 { dst, ea } => {
                let ea_e = ea_expr(ea); let seg = ea_seg(ea);
                let dv = match dst { crate::ir::Reg16::AX=>"ax", crate::ir::Reg16::CX=>"s->cx", crate::ir::Reg16::DX=>"s->dx", crate::ir::Reg16::BX=>"s->bx", crate::ir::Reg16::SP=>"s->sp", crate::ir::Reg16::BP=>"s->bp", crate::ir::Reg16::SI=>"s->si", crate::ir::Reg16::DI=>"s->di" };
                let _ = writeln!(out, "    {{ uint16_t sv=0; uint16_t ea={ea_e}; if(!guest_read16(mem,mem_len,{seg},ea,&sv)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} int32_t r=(int32_t)(int16_t)({dv})*(int32_t)(int16_t)sv; {dv}=(uint16_t)r; s->cf=!((r>=-32768)&&(r<=32767)); s->of=s->cf; s->af_defined=0; }}");
            }
            IrOp::SegOverride { .. } => { /* handled above */ }
            IrOp::Nop => { /* no-op */ }
            IrOp::PushImm16 { imm } => {
                let _ = writeln!(out, "    s->sp -= 2; if(!guest_write16(mem,mem_len,s->ss,s->sp,0x{imm:04X}u)){{s->ax=ax;s->halted=1;s->error_code=2;return;}}");
            }
            IrOp::PushImm8 { imm } => {
                let v = (*imm as i16) as u16;
                let _ = writeln!(out, "    s->sp -= 2; if(!guest_write16(mem,mem_len,s->ss,s->sp,0x{v:04X}u)){{s->ax=ax;s->halted=1;s->error_code=2;return;}}");
            }
            IrOp::PopRm16Reg { reg } => {
                let dst = match reg { crate::ir::Reg16::AX=>"ax", crate::ir::Reg16::CX=>"s->cx", crate::ir::Reg16::DX=>"s->dx", crate::ir::Reg16::BX=>"s->bx", crate::ir::Reg16::SP=>"s->sp", crate::ir::Reg16::BP=>"s->bp", crate::ir::Reg16::SI=>"s->si", crate::ir::Reg16::DI=>"s->di" };
                let _ = writeln!(out, "    {{ uint16_t v=0; if(!guest_read16(mem,mem_len,s->ss,s->sp,&v)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} s->sp += 2; {dst}=v; }}");
            }
            IrOp::PopRm16Mem { ea } => {
                let ea_e = ea_expr(ea); let seg = ea_seg(ea);
                let _ = writeln!(out, "    {{ uint16_t v=0; if(!guest_read16(mem,mem_len,s->ss,s->sp,&v)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} s->sp += 2; if(!guest_write16(mem,mem_len,{seg},{ea_e},v)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} }}");
            }
            IrOp::Loopne { target_offset, fallthrough_offset } => {
                out.push_str("    s->cx = (uint16_t)(s->cx - 1);\n    guest_irq_instruction_retired(s);\n");
                let _ = writeln!(out, "    if (s->cx != 0 && !s->zf) goto loc_{target_offset:04X}; else goto loc_{fallthrough_offset:04X};");
                continue;
            }
            IrOp::Loope { target_offset, fallthrough_offset } => {
                out.push_str("    s->cx = (uint16_t)(s->cx - 1);\n    guest_irq_instruction_retired(s);\n");
                let _ = writeln!(out, "    if (s->cx != 0 && s->zf) goto loc_{target_offset:04X}; else goto loc_{fallthrough_offset:04X};");
                continue;
            }
            IrOp::Loop { target_offset, fallthrough_offset } => {
                out.push_str("    s->cx = (uint16_t)(s->cx - 1);\n    guest_irq_instruction_retired(s);\n");
                let _ = writeln!(out, "    if (s->cx != 0) goto loc_{target_offset:04X}; else goto loc_{fallthrough_offset:04X};");
                continue;
            }
            IrOp::InAlImm8 { imm } => {
                let _ = writeln!(out, "    {{ uint8_t v=0; int rc=(int)guest_port_in8(s,0x{imm:02X}u,&v); if(rc!=GUEST_IO_OK){{s->ax=ax; s->halted=1; s->error_code=(uint16_t)rc; return;}} ax=(uint16_t)((ax&0xFF00u)|v); }}");
            }
            IrOp::InAxImm8 { imm } => {
                let _ = writeln!(out, "    {{ uint16_t v=0; int rc=(int)guest_port_in16(s,0x{imm:02X}u,&v); if(rc!=GUEST_IO_OK){{s->ax=ax; s->halted=1; s->error_code=(uint16_t)rc; return;}} ax=v; }}");
            }
            IrOp::InAxDx => {
                out.push_str("    { uint16_t v=0; int rc=(int)guest_port_in16(s,s->dx,&v); if(rc!=GUEST_IO_OK){ s->ax=ax; s->halted=1; s->error_code=(uint16_t)rc; return; } ax=v; }\n");
            }
            IrOp::OutImm8Al { imm } => {
                let _ = writeln!(out, "    {{ int rc=(int)guest_port_out8(s,0x{imm:02X}u,(uint8_t)(ax&0xFFu)); if(rc!=GUEST_IO_OK){{s->ax=ax; s->halted=1; s->error_code=(uint16_t)rc; return;}} }}");
            }
            IrOp::OutImm8Ax { imm } => {
                let _ = writeln!(out, "    {{ int rc=(int)guest_port_out16(s,0x{imm:02X}u,ax); if(rc!=GUEST_IO_OK){{s->ax=ax; s->halted=1; s->error_code=(uint16_t)rc; return;}} }}");
            }
            IrOp::OutDxAx => {
                out.push_str("    { int rc=(int)guest_port_out16(s,s->dx,ax); if(rc!=GUEST_IO_OK){ s->ax=ax; s->halted=1; s->error_code=(uint16_t)rc; return; } }\n");
            }
            IrOp::XchgReg8Reg8 { dst, src } => {
                let get = |r:&crate::ir::Reg8| match r { crate::ir::Reg8::AL=>"ax&0xFFu".to_string(), crate::ir::Reg8::AH=>"(ax>>8)&0xFFu".to_string(), crate::ir::Reg8::CL=>"s->cx&0xFFu".to_string(), crate::ir::Reg8::CH=>"(s->cx>>8)&0xFFu".to_string(), crate::ir::Reg8::DL=>"s->dx&0xFFu".to_string(), crate::ir::Reg8::DH=>"(s->dx>>8)&0xFFu".to_string(), crate::ir::Reg8::BL=>"s->bx&0xFFu".to_string(), crate::ir::Reg8::BH=>"(s->bx>>8)&0xFFu".to_string() };
                let set = |r:&crate::ir::Reg8, v:&str| match r { crate::ir::Reg8::AL=>format!("ax=(uint16_t)((ax&0xFF00u)|({v}));"), crate::ir::Reg8::AH=>format!("ax=(uint16_t)((ax&0x00FFu)|(({v})<<8));"), crate::ir::Reg8::CL=>format!("s->cx=(uint16_t)((s->cx&0xFF00u)|({v}));"), crate::ir::Reg8::CH=>format!("s->cx=(uint16_t)((s->cx&0x00FFu)|(({v})<<8));"), crate::ir::Reg8::DL=>format!("s->dx=(uint16_t)((s->dx&0xFF00u)|({v}));"), crate::ir::Reg8::DH=>format!("s->dx=(uint16_t)((s->dx&0x00FFu)|(({v})<<8));"), crate::ir::Reg8::BL=>format!("s->bx=(uint16_t)((s->bx&0xFF00u)|({v}));"), crate::ir::Reg8::BH=>format!("s->bx=(uint16_t)((s->bx&0x00FFu)|(({v})<<8));") };
                let a=get(dst); let b=get(src);
                let _ = writeln!(out, "    {{ uint8_t ta=(uint8_t)({a}); uint8_t tb=(uint8_t)({b}); {} {} }}", set(dst,"tb"), set(src,"ta"));
            }
            IrOp::XchgEa8Reg8 { ea, reg } => {
                let ea_e = ea_expr(ea); let seg = ea_seg(ea);
                let get = match reg { crate::ir::Reg8::AL=>"ax&0xFFu", crate::ir::Reg8::AH=>"(ax>>8)&0xFFu", crate::ir::Reg8::CL=>"s->cx&0xFFu", crate::ir::Reg8::CH=>"(s->cx>>8)&0xFFu", crate::ir::Reg8::DL=>"s->dx&0xFFu", crate::ir::Reg8::DH=>"(s->dx>>8)&0xFFu", crate::ir::Reg8::BL=>"s->bx&0xFFu", crate::ir::Reg8::BH=>"(s->bx>>8)&0xFFu" };
                let set = match reg { crate::ir::Reg8::AL=>"ax=(uint16_t)((ax&0xFF00u)|m);", crate::ir::Reg8::AH=>"ax=(uint16_t)((ax&0x00FFu)|((uint16_t)m<<8));", crate::ir::Reg8::CL=>"s->cx=(uint16_t)((s->cx&0xFF00u)|m);", crate::ir::Reg8::CH=>"s->cx=(uint16_t)((s->cx&0x00FFu)|((uint16_t)m<<8));", crate::ir::Reg8::DL=>"s->dx=(uint16_t)((s->dx&0xFF00u)|m);", crate::ir::Reg8::DH=>"s->dx=(uint16_t)((s->dx&0x00FFu)|((uint16_t)m<<8));", crate::ir::Reg8::BL=>"s->bx=(uint16_t)((s->bx&0xFF00u)|m);", crate::ir::Reg8::BH=>"s->bx=(uint16_t)((s->bx&0x00FFu)|((uint16_t)m<<8));" };
                let _ = writeln!(out, "    {{ uint16_t ea={ea_e}; uint8_t m=0; if(!guest_read8(mem,mem_len,{seg},ea,&m)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} uint8_t r=(uint8_t)({get}); if(!guest_write8(mem,mem_len,{seg},ea,r)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} {set} }}");
            }
            IrOp::MovzxReg16Rm8Reg { dst, src } => {
                let get = match src { crate::ir::Reg8::AL=>"ax&0xFFu", crate::ir::Reg8::AH=>"(ax>>8)&0xFFu", crate::ir::Reg8::CL=>"s->cx&0xFFu", crate::ir::Reg8::CH=>"(s->cx>>8)&0xFFu", crate::ir::Reg8::DL=>"s->dx&0xFFu", crate::ir::Reg8::DH=>"(s->dx>>8)&0xFFu", crate::ir::Reg8::BL=>"s->bx&0xFFu", crate::ir::Reg8::BH=>"(s->bx>>8)&0xFFu" };
                let set = match dst { crate::ir::Reg16::AX=>"ax", crate::ir::Reg16::CX=>"s->cx", crate::ir::Reg16::DX=>"s->dx", crate::ir::Reg16::BX=>"s->bx", crate::ir::Reg16::SP=>"s->sp", crate::ir::Reg16::BP=>"s->bp", crate::ir::Reg16::SI=>"s->si", crate::ir::Reg16::DI=>"s->di" };
                let _ = writeln!(out, "    {set} = (uint16_t)({get});");
            }
            IrOp::MovzxReg16Rm8Mem { dst, ea } => {
                let ea_e = ea_expr(ea); let seg = ea_seg(ea);
                let set = match dst { crate::ir::Reg16::AX=>"ax", crate::ir::Reg16::CX=>"s->cx", crate::ir::Reg16::DX=>"s->dx", crate::ir::Reg16::BX=>"s->bx", crate::ir::Reg16::SP=>"s->sp", crate::ir::Reg16::BP=>"s->bp", crate::ir::Reg16::SI=>"s->si", crate::ir::Reg16::DI=>"s->di" };
                let _ = writeln!(out, "    {{ uint8_t v=0; if(!guest_read8(mem,mem_len,{seg},{ea_e},&v)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} {set}=(uint16_t)v; }}");
            }
            IrOp::MovzxReg16Rm16Reg { dst, src } => {
                let get = match src { crate::ir::Reg16::AX=>"ax", crate::ir::Reg16::CX=>"s->cx", crate::ir::Reg16::DX=>"s->dx", crate::ir::Reg16::BX=>"s->bx", crate::ir::Reg16::SP=>"s->sp", crate::ir::Reg16::BP=>"s->bp", crate::ir::Reg16::SI=>"s->si", crate::ir::Reg16::DI=>"s->di" };
                let set = match dst { crate::ir::Reg16::AX=>"ax", crate::ir::Reg16::CX=>"s->cx", crate::ir::Reg16::DX=>"s->dx", crate::ir::Reg16::BX=>"s->bx", crate::ir::Reg16::SP=>"s->sp", crate::ir::Reg16::BP=>"s->bp", crate::ir::Reg16::SI=>"s->si", crate::ir::Reg16::DI=>"s->di" };
                let _ = writeln!(out, "    {set} = (uint16_t)({get});");
            }
            IrOp::MovzxReg16Rm16Mem { dst, ea } => {
                let ea_e = ea_expr(ea); let seg = ea_seg(ea);
                let set = match dst { crate::ir::Reg16::AX=>"ax", crate::ir::Reg16::CX=>"s->cx", crate::ir::Reg16::DX=>"s->dx", crate::ir::Reg16::BX=>"s->bx", crate::ir::Reg16::SP=>"s->sp", crate::ir::Reg16::BP=>"s->bp", crate::ir::Reg16::SI=>"s->si", crate::ir::Reg16::DI=>"s->di" };
                let _ = writeln!(out, "    {{ uint16_t v=0; if(!guest_read16(mem,mem_len,{seg},{ea_e},&v)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} {set}=v; }}");
            }
            IrOp::MovsxReg16Rm8Reg { dst, src } => {
                let get = match src { crate::ir::Reg8::AL=>"ax&0xFFu", crate::ir::Reg8::AH=>"(ax>>8)&0xFFu", crate::ir::Reg8::CL=>"s->cx&0xFFu", crate::ir::Reg8::CH=>"(s->cx>>8)&0xFFu", crate::ir::Reg8::DL=>"s->dx&0xFFu", crate::ir::Reg8::DH=>"(s->dx>>8)&0xFFu", crate::ir::Reg8::BL=>"s->bx&0xFFu", crate::ir::Reg8::BH=>"(s->bx>>8)&0xFFu" };
                let set = match dst { crate::ir::Reg16::AX=>"ax", crate::ir::Reg16::CX=>"s->cx", crate::ir::Reg16::DX=>"s->dx", crate::ir::Reg16::BX=>"s->bx", crate::ir::Reg16::SP=>"s->sp", crate::ir::Reg16::BP=>"s->bp", crate::ir::Reg16::SI=>"s->si", crate::ir::Reg16::DI=>"s->di" };
                let _ = writeln!(out, "    {set} = (uint16_t)(int16_t)(int8_t)(uint8_t)({get});");
            }
            IrOp::MovsxReg16Rm8Mem { dst, ea } => {
                let ea_e = ea_expr(ea); let seg = ea_seg(ea);
                let set = match dst { crate::ir::Reg16::AX=>"ax", crate::ir::Reg16::CX=>"s->cx", crate::ir::Reg16::DX=>"s->dx", crate::ir::Reg16::BX=>"s->bx", crate::ir::Reg16::SP=>"s->sp", crate::ir::Reg16::BP=>"s->bp", crate::ir::Reg16::SI=>"s->si", crate::ir::Reg16::DI=>"s->di" };
                let _ = writeln!(out, "    {{ uint8_t v=0; if(!guest_read8(mem,mem_len,{seg},{ea_e},&v)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} {set}=(uint16_t)(int16_t)(int8_t)v; }}");
            }
            IrOp::MovsxReg16Rm16Reg { dst, src } => {
                let get = match src { crate::ir::Reg16::AX=>"ax", crate::ir::Reg16::CX=>"s->cx", crate::ir::Reg16::DX=>"s->dx", crate::ir::Reg16::BX=>"s->bx", crate::ir::Reg16::SP=>"s->sp", crate::ir::Reg16::BP=>"s->bp", crate::ir::Reg16::SI=>"s->si", crate::ir::Reg16::DI=>"s->di" };
                let set = match dst { crate::ir::Reg16::AX=>"ax", crate::ir::Reg16::CX=>"s->cx", crate::ir::Reg16::DX=>"s->dx", crate::ir::Reg16::BX=>"s->bx", crate::ir::Reg16::SP=>"s->sp", crate::ir::Reg16::BP=>"s->bp", crate::ir::Reg16::SI=>"s->si", crate::ir::Reg16::DI=>"s->di" };
                let _ = writeln!(out, "    {set} = (uint16_t)({get});");
            }
            IrOp::MovsxReg16Rm16Mem { dst, ea } => {
                let ea_e = ea_expr(ea); let seg = ea_seg(ea);
                let set = match dst { crate::ir::Reg16::AX=>"ax", crate::ir::Reg16::CX=>"s->cx", crate::ir::Reg16::DX=>"s->dx", crate::ir::Reg16::BX=>"s->bx", crate::ir::Reg16::SP=>"s->sp", crate::ir::Reg16::BP=>"s->bp", crate::ir::Reg16::SI=>"s->si", crate::ir::Reg16::DI=>"s->di" };
                let _ = writeln!(out, "    {{ uint16_t v=0; if(!guest_read16(mem,mem_len,{seg},{ea_e},&v)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} {set}=v; }}");
            }
            IrOp::UnaryReg16 { op, reg } => {
                let rv = match reg { crate::ir::Reg16::AX=>"ax", crate::ir::Reg16::CX=>"s->cx", crate::ir::Reg16::DX=>"s->dx", crate::ir::Reg16::BX=>"s->bx", crate::ir::Reg16::SP=>"s->sp", crate::ir::Reg16::BP=>"s->bp", crate::ir::Reg16::SI=>"s->si", crate::ir::Reg16::DI=>"s->di" };
                match *op {
                    3 => { let _ = writeln!(out, "    {{ uint16_t a={rv}; uint16_t rr=(uint16_t)(0-a); s->cf=(a!=0); s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); s->of=(uint8_t)(a==0x8000u); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {rv}=rr; }}"); }
                    4 => { let _ = writeln!(out, "    {{ uint32_t r=(uint32_t)ax*(uint32_t)({rv}); ax=(uint16_t)r; s->dx=(uint16_t)(r>>16); s->cf=(s->dx!=0); s->of=s->cf; s->zf=(ax==0); s->sf=(uint8_t)(ax>>15); s->af_defined=0; }}"); }
                    5 => { let _ = writeln!(out, "    {{ int32_t r=(int32_t)(int16_t)ax*(int32_t)(int16_t)({rv}); uint16_t lo=(uint16_t)r; uint16_t hi=(uint16_t)((uint32_t)r>>16); ax=lo; s->dx=hi; s->cf=!((hi==0 && (lo&0x8000u)==0) || (hi==0xFFFFu && (lo&0x8000u)!=0)); s->of=s->cf; s->af_defined=0; }}"); }
                    6 => { let _ = writeln!(out, "    {{ uint16_t d={rv}; if(d==0){{s->ax=ax;s->halted=1;s->error_code=0x00DE;return;}} uint32_t n=((uint32_t)s->dx<<16)|ax; uint16_t qv=(uint16_t)(n/d); uint16_t rvv=(uint16_t)(n%d); ax=qv; s->dx=rvv; s->af_defined=0; }}"); }
                    7 => { let _ = writeln!(out, "    {{ int16_t d=(int16_t)({rv}); if(d==0){{s->ax=ax;s->halted=1;s->error_code=0x00DE;return;}} int32_t n=(int32_t)(((uint32_t)s->dx<<16)|ax); int32_t qv=n/d; int32_t rvv=n%d; if(qv>32767||qv<-32768){{s->ax=ax;s->halted=1;s->error_code=0x00DE;return;}} ax=(uint16_t)(int16_t)qv; s->dx=(uint16_t)(int16_t)rvv; s->af_defined=0; }}"); }
                    _ => { let _ = writeln!(out, "    s->ax=ax; s->halted=1; s->error_code=2; return; /* unsupported unary16 */"); }
                }
            }
            IrOp::UnaryEa16 { op, ea } => {
                let ea_e = ea_expr(ea); let seg = ea_seg(ea);
                match *op {
                    3 => { let _ = writeln!(out, "    {{ uint16_t a=0; uint16_t ea={ea_e}; if(!guest_read16(mem,mem_len,{seg},ea,&a)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} uint16_t rr=(uint16_t)(0-a); s->cf=(a!=0); s->zf=(rr==0); s->sf=(uint8_t)(rr>>15); s->of=(uint8_t)(a==0x8000u); uint8_t p=(uint8_t)rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; if(!guest_write16(mem,mem_len,{seg},ea,rr)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} }}"); }
                    4 => { let _ = writeln!(out, "    {{ uint16_t a=0; uint16_t ea={ea_e}; if(!guest_read16(mem,mem_len,{seg},ea,&a)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} uint32_t r=(uint32_t)ax*(uint32_t)a; ax=(uint16_t)r; s->dx=(uint16_t)(r>>16); s->cf=(s->dx!=0); s->of=s->cf; s->af_defined=0; }}"); }
                    5 => { let _ = writeln!(out, "    {{ uint16_t a=0; uint16_t ea={ea_e}; if(!guest_read16(mem,mem_len,{seg},ea,&a)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} int32_t r=(int32_t)(int16_t)ax*(int32_t)(int16_t)a; uint16_t lo=(uint16_t)r; uint16_t hi=(uint16_t)((uint32_t)r>>16); ax=lo; s->dx=hi; s->cf=!((hi==0 && (lo&0x8000u)==0) || (hi==0xFFFFu && (lo&0x8000u)!=0)); s->of=s->cf; s->af_defined=0; }}"); }
                    6 => { let _ = writeln!(out, "    {{ uint16_t d=0; uint16_t ea={ea_e}; if(!guest_read16(mem,mem_len,{seg},ea,&d)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} if(d==0){{s->ax=ax;s->halted=1;s->error_code=0x00DE;return;}} uint32_t n=((uint32_t)s->dx<<16)|ax; uint16_t qv=(uint16_t)(n/d); uint16_t rvv=(uint16_t)(n%d); ax=qv; s->dx=rvv; s->af_defined=0; }}"); }
                    7 => { let _ = writeln!(out, "    {{ uint16_t dv=0; uint16_t ea={ea_e}; if(!guest_read16(mem,mem_len,{seg},ea,&dv)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} int16_t d=(int16_t)dv; if(d==0){{s->ax=ax;s->halted=1;s->error_code=0x00DE;return;}} int32_t n=(int32_t)(((uint32_t)s->dx<<16)|ax); int32_t qv=n/d; int32_t rvv=n%d; if(qv>32767||qv<-32768){{s->ax=ax;s->halted=1;s->error_code=0x00DE;return;}} ax=(uint16_t)(int16_t)qv; s->dx=(uint16_t)(int16_t)rvv; s->af_defined=0; }}"); }
                    _ => { let _ = writeln!(out, "    s->ax=ax; s->halted=1; s->error_code=2; return; /* unsupported unary16 ea */"); }
                }
            }
            IrOp::UnaryReg8 { op, reg } => {
                let get = match reg { crate::ir::Reg8::AL=>"(uint8_t)(ax&0xFFu)".to_string(), crate::ir::Reg8::AH=>"((uint8_t)(ax>>8))".to_string(), crate::ir::Reg8::CL=>"(uint8_t)(s->cx&0xFFu)".to_string(), crate::ir::Reg8::CH=>"((uint8_t)(s->cx>>8))".to_string(), crate::ir::Reg8::DL=>"(uint8_t)(s->dx&0xFFu)".to_string(), crate::ir::Reg8::DH=>"((uint8_t)(s->dx>>8))".to_string(), crate::ir::Reg8::BL=>"(uint8_t)(s->bx&0xFFu)".to_string(), crate::ir::Reg8::BH=>"((uint8_t)(s->bx>>8))".to_string() };
                let store = |v:&str| match reg { crate::ir::Reg8::AL=>format!("ax=(uint16_t)((ax&0xFF00u)|({v}));"), crate::ir::Reg8::AH=>format!("ax=(uint16_t)((ax&0x00FFu)|((uint16_t)({v})<<8));"), crate::ir::Reg8::CL=>format!("s->cx=(uint16_t)((s->cx&0xFF00u)|({v}));"), crate::ir::Reg8::CH=>format!("s->cx=(uint16_t)((s->cx&0x00FFu)|((uint16_t)({v})<<8));"), crate::ir::Reg8::DL=>format!("s->dx=(uint16_t)((s->dx&0xFF00u)|({v}));"), crate::ir::Reg8::DH=>format!("s->dx=(uint16_t)((s->dx&0x00FFu)|((uint16_t)({v})<<8));"), crate::ir::Reg8::BL=>format!("s->bx=(uint16_t)((s->bx&0xFF00u)|({v}));"), crate::ir::Reg8::BH=>format!("s->bx=(uint16_t)((s->bx&0x00FFu)|((uint16_t)({v})<<8));") };
                match *op {
                    3 => { let st = store("rr"); let _ = writeln!(out, "    {{ uint8_t a={get}; uint8_t rr=(uint8_t)(0-a); s->cf=(a!=0); s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); s->of=(uint8_t)(a==0x80u); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; {st} }}"); }
                    4 => { let _ = writeln!(out, "    {{ uint16_t r=(uint16_t)(uint8_t)(ax&0xFFu)*(uint16_t)({get}); ax=r; s->cf=((ax&0xFF00u)!=0); s->of=s->cf; s->af_defined=0; }}"); }
                    _ => { let _ = writeln!(out, "    s->ax=ax; s->halted=1; s->error_code=2; return; /* unsupported unary8 */"); }
                }
            }
            IrOp::UnaryEa8 { op, ea } => {
                let ea_e = ea_expr(ea); let seg = ea_seg(ea);
                match *op {
                    3 => { let _ = writeln!(out, "    {{ uint16_t ea={ea_e}; uint8_t a=0; if(!guest_read8(mem,mem_len,{seg},ea,&a)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} uint8_t rr=(uint8_t)(0-a); s->cf=(a!=0); s->zf=(rr==0); s->sf=(uint8_t)(rr>>7); s->of=(uint8_t)(a==0x80u); uint8_t p=rr; p^=p>>4; p^=p>>2; p^=p>>1; s->pf=(uint8_t)((p&1)==0); s->af_defined=0; if(!guest_write8(mem,mem_len,{seg},ea,rr)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} }}"); }
                    4 => { let _ = writeln!(out, "    {{ uint16_t ea={ea_e}; uint8_t a=0; if(!guest_read8(mem,mem_len,{seg},ea,&a)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} uint16_t r=(uint16_t)(uint8_t)(ax&0xFFu)*(uint16_t)a; ax=r; s->cf=((ax&0xFF00u)!=0); s->of=s->cf; s->af_defined=0; }}"); }
                    _ => { let _ = writeln!(out, "    s->ax=ax; s->halted=1; s->error_code=2; return; /* unsupported unary8 ea */"); }
                }
            }
            IrOp::CallEa16 { ea } => {
                let ea_e = ea_expr(ea); let seg = ea_seg(ea);
                let _ = writeln!(out, "    {{ uint16_t tgt=0; uint16_t ea={ea_e}; if(!guest_read16(mem,mem_len,{seg},ea,&tgt)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} guest_irq_instruction_retired(s); if(!guest_push16(s,mem,mem_len,0x{:04X}u)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} pc=tgt; goto dispatch; }}", ins.source_offset.wrapping_add(ins.source_len));
                continue;
            }
            IrOp::CallReg16 { reg } => {
                let rv = match reg { crate::ir::Reg16::AX=>"ax", crate::ir::Reg16::CX=>"s->cx", crate::ir::Reg16::DX=>"s->dx", crate::ir::Reg16::BX=>"s->bx", crate::ir::Reg16::SP=>"s->sp", crate::ir::Reg16::BP=>"s->bp", crate::ir::Reg16::SI=>"s->si", crate::ir::Reg16::DI=>"s->di" };
                let _ = writeln!(out, "    {{ uint16_t tgt={rv}; guest_irq_instruction_retired(s); if(!guest_push16(s,mem,mem_len,0x{:04X}u)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} pc=tgt; goto dispatch; }}", ins.source_offset.wrapping_add(ins.source_len));
                continue;
            }
            IrOp::JmpEa16 { ea } => {
                let ea_e = ea_expr(ea); let seg = ea_seg(ea);
                let _ = writeln!(out, "    {{ uint16_t tgt=0; uint16_t ea={ea_e}; if(!guest_read16(mem,mem_len,{seg},ea,&tgt)){{s->ax=ax;s->halted=1;s->error_code=2;return;}} guest_irq_instruction_retired(s); pc=tgt; goto dispatch; }}");
                continue;
            }
            IrOp::JmpReg16 { reg } => {
                let rv = match reg { crate::ir::Reg16::AX=>"ax", crate::ir::Reg16::CX=>"s->cx", crate::ir::Reg16::DX=>"s->dx", crate::ir::Reg16::BX=>"s->bx", crate::ir::Reg16::SP=>"s->sp", crate::ir::Reg16::BP=>"s->bp", crate::ir::Reg16::SI=>"s->si", crate::ir::Reg16::DI=>"s->di" };
                let _ = writeln!(out, "    {{ uint16_t tgt={rv}; guest_irq_instruction_retired(s); pc=tgt; goto dispatch; }}");
                continue;
            }
            IrOp::Unsupported { name } => {
                let _ = writeln!(out, "    // {name} not modeled");
                out.push_str("    s->ax=ax; s->halted=1; s->error_code=0x00EE; return;\n");
                continue;
            }
            IrOp::CallRel16 { target_offset, return_offset } => {
                out.push_str("    guest_irq_instruction_retired(s);\n");
                if opts.emit_real_calls {
                    let _ = writeln!(out, "    if (!guest_push16(s, mem, mem_len, 0x{return_offset:04X}u)) {{ s->ax=ax; s->halted=1; s->error_code=2; return; }}");
                    let _ = writeln!(out, "    goto loc_{target_offset:04X};");
                } else {
                    let _ = writeln!(out, "    /* BLOCKED: unresolved CALL to 0x{target_offset:04X} (return 0x{return_offset:04X}) */");
                    out.push_str("    s->ax=ax; s->halted=1; s->error_code=1; return;\n");
                }
                continue;
            }
            IrOp::RetNear => {
                if opts.emit_real_calls {
                    out.push_str("    { uint16_t ret_ip=0; if (!guest_pop16(s, mem, mem_len, &ret_ip)) { s->ax=ax; s->halted=1; s->error_code=2; return; } s->ax=ax; guest_irq_instruction_retired(s); pc=ret_ip; goto dispatch; }\n");
                } else {
                    out.push_str("    s->ax=ax;\n");
                    out.push_str("    if (!guest_ret_near(s, mem, mem_len)) return;\n");
                    out.push_str("    guest_irq_instruction_retired(s);\n");
                    out.push_str("    return;\n");
                }
                continue;
            }
            IrOp::RetImm16 { imm } => {
                if opts.emit_real_calls {
                    let _ = writeln!(out, "    {{ uint16_t ret_ip=0; if (!guest_pop16(s, mem, mem_len, &ret_ip)) {{ s->ax=ax; s->halted=1; s->error_code=2; return; }} s->sp = (uint16_t)(s->sp + 0x{imm:04X}u); s->ax=ax; guest_irq_instruction_retired(s); pc=ret_ip; goto dispatch; }}");
                } else {
                    let _ = writeln!(out, "    s->ax=ax; if (!guest_ret_near(s, mem, mem_len)) return; s->sp = (uint16_t)(s->sp + 0x{imm:04X}u); guest_irq_instruction_retired(s); return;");
                }
                continue;
            }
            IrOp::Cli => { out.push_str("    guest_irq_cli(s);\n"); }
            IrOp::Sti => { out.push_str("    guest_irq_sti(s);\n"); }
            IrOp::Clc => { out.push_str("    s->cf=0;\n"); }
            IrOp::Stc => { out.push_str("    s->cf=1;\n"); }
        }
        out.push_str("    s->seg_ovr_active = 0;\n");
        out.push_str("    guest_irq_instruction_retired(s);\n");
        let next = ins.source_offset.wrapping_add(ins.source_len);
        let _ = writeln!(out, "    goto loc_{next:04X};");
    }
    let end = program.instrs.last()
        .map(|i| i.source_offset.wrapping_add(i.source_len))
        .unwrap_or(opts.entry_offset);
    let last_falls_through = program.instrs.last().map(|i| {
        !matches!(i.op, IrOp::Jz{..} | IrOp::Jne{..} | IrOp::Jcxz{..} | IrOp::Loopne{..} | IrOp::Loope{..} | IrOp::Loop{..} | IrOp::Jmp{..} | IrOp::Jcc{..} | IrOp::CallRel16{..} | IrOp::RetNear | IrOp::RetImm16{..} | IrOp::IntImm8{..} | IrOp::CallFar{..} | IrOp::CallFarConst{..} | IrOp::RetFar | IrOp::Iret | IrOp::Wait | IrOp::Hlt | IrOp::StringOp{..} | IrOp::SegOverride{..} | IrOp::Unsupported{..} | IrOp::CallEa16{..} | IrOp::CallReg16{..} | IrOp::JmpEa16{..} | IrOp::JmpReg16{..})
    }).unwrap_or(true);
    if last_falls_through {
        let _ = writeln!(out, "loc_{end:04X}:");
    }
    out.push_str("    s->ax=ax; s->halted=1; s->error_code=2; return;\n");
    if opts.emit_real_calls {
        out.push_str("dispatch:\n");
        out.push_str("    switch (pc & 0xFFFFu) {\n");
        for ins in &program.instrs {
            let _ = writeln!(out, "        case 0x{:04X}u: goto loc_{:04X};", ins.source_offset, ins.source_offset);
        }
        out.push_str("        default: s->ax=ax; s->ip=(uint16_t)pc; s->halted=1; s->error_code=2; return; /* unknown dispatch target */\n");
        out.push_str("    }\n");
    }
    out.push_str("}\n");
    Ok(out)
}
