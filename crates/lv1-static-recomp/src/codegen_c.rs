use crate::ir::{IrOp, IrProgram};
use std::fmt::Write;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodegenError {
    pub reason: String,
}
impl std::fmt::Display for CodegenError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "codegen error: {}", self.reason) }
}
impl std::error::Error for CodegenError {}

pub struct CodegenOptions {
    pub function_name: String,
    pub entry_offset: u16,
    /// If true, emit CALL sites as fail-fast runtime guards (still AOT code). Default false => fail at codegen.
    pub allow_call_failfast_stub: bool,
}

impl Default for CodegenOptions {
    fn default() -> Self {
        Self { function_name: "candidate_a".into(), entry_offset: 0x2352, allow_call_failfast_stub: false }
    }
}

fn emit_read_u16(out: &mut String) {
    out.push_str("static inline uint16_t rd16(const uint8_t* mem, uint16_t addr) { return (uint16_t)(mem[addr] | ((uint16_t)mem[(uint16_t)(addr+1)] << 8)); }\n");
}
fn emit_write_u16(out: &mut String) {
    out.push_str("static inline void wr16(uint8_t* mem, uint16_t addr, uint16_t v) { mem[addr] = (uint8_t)(v & 0xFF); mem[(uint16_t)(addr+1)] = (uint8_t)((v >> 8) & 0xFF); }\n");
}

pub fn generate_c(program: &IrProgram, opts: &CodegenOptions) -> Result<String, CodegenError> {
    // preflight: ensure we support all ops / no unresolved calls unless stub allowed
    for ins in &program.instrs {
        if let IrOp::CallRel16 { target_offset, .. } = ins.op {
            if !opts.allow_call_failfast_stub {
                return Err(CodegenError{reason: format!("unsupported CALL rel16 to 0x{target_offset:04X} at source 0x{:04X} (callee contract unresolved). Use allow_call_failfast_stub only for explicit blocked-path harness.", ins.source_offset)});
            }
        }
    }

    let mut out = String::new();
    out.push_str("// AOT-generated C for LV1 Candidate A subset (x86-16 -> C; compilable for ARM64).\n");
    out.push_str("// No runtime x86 interpreter. Unsupported paths fail fast.\n");
    out.push_str("#include <stdint.h>\n#include <stddef.h>\n\n");
    emit_read_u16(&mut out);
    emit_write_u16(&mut out);
    out.push_str("\n");
    out.push_str("typedef struct {\n");
    out.push_str("    uint16_t ax;\n");
    out.push_str("    uint16_t ip;\n");
    out.push_str("    uint16_t sp;\n");
    out.push_str("    uint8_t zf, sf, pf, cf, of;\n");
    out.push_str("    uint8_t af_defined; // 0 = undefined/not compared\n");
    out.push_str("    uint8_t af;\n");
    out.push_str("    uint8_t halted;\n");
    out.push_str("    uint16_t error_code; // 0=ok,1=unsupported_call,2=bad_stack\n");
    out.push_str("} GuestState;\n\n");
    out.push_str("static inline void set_zspf_cf_of(GuestState* s, uint16_t v) {\n");
    out.push_str("    s->zf = (v == 0) ? 1 : 0;\n");
    out.push_str("    s->sf = ((v & 0x8000) != 0) ? 1 : 0;\n");
    out.push_str("    uint8_t p = (uint8_t)(v & 0xFF);\n");
    out.push_str("    p ^= p >> 4; p ^= p >> 2; p ^= p >> 1;\n");
    out.push_str("    s->pf = ((p & 1) == 0) ? 1 : 0; // even parity\n");
    out.push_str("    s->cf = 0; s->of = 0; s->af_defined = 0;\n");
    out.push_str("}\n\n");

    let _ = writeln!(out, "void {}(GuestState* s, uint8_t* mem, size_t mem_len) {{", opts.function_name);
    out.push_str("    if (!s || !mem || mem_len < 0x10000) { if (s) { s->halted=1; s->error_code=2; } return; }\n");
    out.push_str("    uint16_t ax = s->ax;\n");
    out.push_str("    (void)ax;\n");
    let _ = writeln!(out, "    goto loc_{:04X};", opts.entry_offset);

    // emit labels for all instruction offsets that may be targets
    for ins in &program.instrs {
        let _ = writeln!(out, "loc_{:04X}:", ins.source_offset);
        let _ = writeln!(out, "    s->ip = 0x{:04X};", ins.source_offset);
        match &ins.op {
            IrOp::MovAxImm16(imm) => {
                let _ = writeln!(out, "    ax = 0x{:04X};", imm);
            }
            IrOp::LoadAxMem16 { addr } => {
                let _ = writeln!(out, "    ax = rd16(mem, 0x{:04X});", addr);
            }
            IrOp::StoreAxMem16 { addr } => {
                let _ = writeln!(out, "    wr16(mem, 0x{:04X}, ax);", addr);
            }
            IrOp::TestMemImm16 { addr, imm } => {
                let _ = writeln!(out, "    {{ uint16_t tmp = (uint16_t)(rd16(mem, 0x{:04X}) & 0x{:04X}); set_zspf_cf_of(s, tmp); }}", addr, imm);
            }
            IrOp::OrAxMem16 { addr } => {
                let _ = writeln!(out, "    ax = (uint16_t)(ax | rd16(mem, 0x{:04X})); set_zspf_cf_of(s, ax);", addr);
            }
            IrOp::XorAxMem16 { addr } => {
                let _ = writeln!(out, "    ax = (uint16_t)(ax ^ rd16(mem, 0x{:04X})); set_zspf_cf_of(s, ax);", addr);
            }
            IrOp::AndAxMem16 { addr } => {
                let _ = writeln!(out, "    ax = (uint16_t)(ax & rd16(mem, 0x{:04X})); set_zspf_cf_of(s, ax);", addr);
            }
            IrOp::Jz { target_offset, fallthrough_offset } => {
                let _ = writeln!(out, "    if (s->zf) goto loc_{:04X}; else goto loc_{:04X};", target_offset, fallthrough_offset);
                continue; // control flow emitted
            }
            IrOp::CallRel16 { target_offset, return_offset } => {
                if opts.allow_call_failfast_stub {
                    let _ = writeln!(out, "    /* BLOCKED: unresolved CALL to 0x{target_offset:04X} (return 0x{return_offset:04X}) */");
                    out.push_str("    s->ax = ax; s->halted = 1; s->error_code = 1; return;\n");
                } else {
                    return Err(CodegenError{reason: format!("CALL rel16 to 0x{target_offset:04X} reached codegen unexpectedly")});
                }
                continue;
            }
            IrOp::RetNear => {
                out.push_str("    { uint16_t ret = rd16(mem, s->sp); s->sp = (uint16_t)(s->sp + 2); s->ip = ret; s->ax = ax; s->halted = 1; s->error_code = 0; return; }\n");
                continue;
            }
        }
        // fallthrough to next sequential instruction label
        let next = ins.source_offset.wrapping_add(ins.source_len);
        let _ = writeln!(out, "    goto loc_{:04X};", next);
    }
    // synthetic end label (in case RET falls off range)
    let end = program.instrs.last().map(|i| i.source_offset.wrapping_add(i.source_len)).unwrap_or(opts.entry_offset);
    let _ = writeln!(out, "loc_{:04X}:", end);
    out.push_str("    s->ax = ax; s->halted = 1; s->error_code = 2; return;\n");
    out.push_str("}\n");
    Ok(out)
}
