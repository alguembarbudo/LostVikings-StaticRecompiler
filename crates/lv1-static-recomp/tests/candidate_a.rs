use lv1_static_recomp::decoder::{self, Instr, X86Reg16};
use lv1_static_recomp::ir::{self, IrOp};
use lv1_static_recomp::{codegen_aarch64, codegen_c, decode_candidate_a, lower_candidate_a, CANDIDATE_A_BYTES, CANDIDATE_A_END, CANDIDATE_A_START};

fn candidate_buf() -> Vec<u8> {
    let mut buf = vec![0u8; (CANDIDATE_A_END as usize) + 2];
    let start = CANDIDATE_A_START as usize;
    buf[start..start + CANDIDATE_A_BYTES.len()].copy_from_slice(CANDIDATE_A_BYTES);
    buf
}

#[test]
fn decode_candidate_a_has_14_instructions_and_expected_shape() {
    let decoded = decode_candidate_a().expect("decode");
    assert_eq!(decoded.len(), 14);
    assert_eq!(decoded[0].offset, 0x2352);
    assert_eq!(decoded[0].len, 3);
    assert!(matches!(decoded[0].instr, Instr::MovRegImm16 { reg: X86Reg16::AX, imm: 0x0000 }));
    assert!(matches!(decoded[1].instr, Instr::TestMemAbsImm16 { addr: 0x86DA, imm: 0xFFFF }));
    assert!(matches!(decoded[2].instr, Instr::JzRel8 { disp: 6, target: 0x2363 }));
    assert!(matches!(decoded[3].instr, Instr::CallRel16 { disp, target: 0x2EF8, return_ip: 0x2360 } if disp == 0x0B98));
    assert!(matches!(decoded[4].instr, Instr::MovRegMemAbs16 { reg: X86Reg16::AX, addr: 0x86DC }));
    assert!(matches!(decoded[5].instr, Instr::OrRegMemAbs16 { reg: X86Reg16::AX, addr: 0x86DE }));
    assert!(matches!(decoded[6].instr, Instr::MovMemAbsReg16 { addr: 0x03B6, reg: X86Reg16::AX }));
    assert!(matches!(decoded[13].instr, Instr::RetNear));
    let end_next = decoded.last().unwrap().offset + decoded.last().unwrap().len;
    assert_eq!(end_next, CANDIDATE_A_END + 1);
}

#[test]
fn lower_candidate_a_preserves_semantic_ops() {
    let irp = lower_candidate_a().expect("lower");
    assert_eq!(irp.start_offset, 0x2352);
    assert_eq!(irp.instrs.len(), 14);
    assert!(matches!(irp.instrs[2].op, IrOp::Jz { target_offset: 0x2363, fallthrough_offset: 0x235D }));
    assert!(matches!(irp.instrs[3].op, IrOp::CallRel16 { target_offset: 0x2EF8, return_offset: 0x2360 }));
    assert!(matches!(irp.instrs[13].op, IrOp::RetNear));
}

#[test]
fn candidate_a_ir_memory_access_set_matches_contract() {
    let irp = lower_candidate_a().expect("lower");
    let mut reads = std::collections::BTreeSet::new();
    let mut writes = std::collections::BTreeSet::new();
    for ins in &irp.instrs {
        match ins.op {
            IrOp::LoadAxMem16 { addr }
            | IrOp::TestMemImm16 { addr, .. }
            | IrOp::OrAxMem16 { addr }
            | IrOp::XorAxMem16 { addr }
            | IrOp::AndAxMem16 { addr } => {
                reads.insert(addr);
            }
            IrOp::StoreAxMem16 { addr } | IrOp::StoreImm16 { addr, .. } | IrOp::StoreImm8 { addr, .. } => {
                writes.insert(addr);
            }
            _ => {}
        }
    }
    assert_eq!(
        reads,
        std::collections::BTreeSet::from([0x86DA, 0x86DC, 0x86DE, 0x03B6, 0x03BA]),
        "guest memory read set must match the documented contract"
    );
    assert_eq!(
        writes,
        std::collections::BTreeSet::from([0x03B6, 0x03B8, 0x03BA]),
        "guest memory write set must match the documented contract"
    );
}

#[test]
fn emit_c_fails_fast_on_unresolved_call() {
    let irp = lower_candidate_a().expect("lower");
    let opts = codegen_c::CodegenOptions::default();
    let err = codegen_c::generate_c(&irp, &opts).expect_err("must fail fast on unresolved CALL");
    assert!(err.to_string().contains("CALL"), "err={err}");
}

#[test]
fn emit_c_allows_explicit_blocked_stub_and_contains_branch() {
    let irp = lower_candidate_a().expect("lower");
    let opts = codegen_c::CodegenOptions { allow_call_failfast_stub: true, ..Default::default() };
    let c = codegen_c::generate_c(&irp, &opts).expect("emit c");
    assert!(c.contains("goto loc_2363"));
    assert!(c.contains("goto loc_235D"));
    assert!(c.contains("BLOCKED: unresolved CALL to 0x2EF8"));
    assert!(c.contains("guest_read16(mem, mem_len, s->ds, 0x86DA"));
    assert!(c.contains("guest_write16(mem, mem_len, s->ds, 0x03B8, ax)"));
}

#[test]
fn emit_aarch64_fails_fast_on_unresolved_call() {
    let irp = lower_candidate_a().expect("lower");
    let opts = codegen_aarch64::AArch64Options::default();
    let err = codegen_aarch64::generate_aarch64(&irp, &opts).expect_err("must fail fast");
    assert!(err.to_string().contains("CALL"));
}

#[test]
fn emit_aarch64_uses_segmented_runtime_contract() {
    let irp = lower_candidate_a().expect("lower");
    let opts = codegen_aarch64::AArch64Options { allow_call_failfast_stub: true, ..Default::default() };
    let asm = codegen_aarch64::generate_aarch64(&irp, &opts).expect("emit aarch64");
    assert!(asm.contains("x0=GuestState*, x1=guest_mem(u8*), x2=guest_mem_len"));
    assert!(asm.contains("ldrh w9, [x19, #20]")); // DS
    assert!(asm.contains("ldrh w9, [x19, #24]")); // SS (RET)
    assert!(asm.contains("strh w11, [x19, #16]")); // IP on RET
    assert!(asm.contains("strh w10, [x19, #14]")); // SP on RET
    assert!(asm.contains("// BLOCKED CALL: unresolved call to 0x2EF8"));
    assert!(asm.contains("cbz x0, .Lnull_state"));
    assert!(asm.contains("movz x9, #0x10, lsl #16"));
    assert!(asm.contains("b.lo .Lbad_args"));
    assert!(asm.contains("mov x19, x0"));
    assert!(asm.contains("mov x20, x1"));
    assert!(asm.contains("mov x21, x2"));
    assert!(asm.contains("ldrh w22, [x19, #0]"));
    assert!(asm.contains("cmp x12, x21"));
    assert!(asm.contains("strb w22, [x14]"));
    assert!(!asm.lines().any(|l| l.trim() == "cmp x12, x2"), "x2 must not be reused after ABI arguments are saved");
    assert!(asm.contains("stp x19, x20, [sp, #-16]!"));
    assert!(asm.contains("stp x21, x22, [sp, #-16]!"));
    assert!(asm.contains("ldp x21, x22, [sp], #16"));
    assert!(asm.contains("ldp x19, x20, [sp], #16"));

}

#[test]
fn emit_aarch64_wraps_each_word_byte_and_uses_shared_memory_fault() {
    let program = ir::IrProgram {
        start_offset: 0x1000,
        instrs: vec![
            ir::IrInstr { source_offset: 0x1000, source_len: 3, op: IrOp::LoadAxMem16 { addr: 0xFFFF } },
            ir::IrInstr { source_offset: 0x1003, source_len: 1, op: IrOp::RetNear },
        ],
    };
    let asm = codegen_aarch64::generate_aarch64(&program, &codegen_aarch64::AArch64Options::default()).expect("emit");
    assert!(asm.contains("mov w10, #0x0000"), "second byte must use wrapped 16-bit offset");
    assert!(asm.contains("b.hs .Lmem_fault"));
    assert!(asm.contains(".Lmem_fault:"));
    assert!(!asm.contains(".Lmemerr_"));
}

#[test]
fn decode_rejects_unknown_opcode() {
    let mut buf = candidate_buf();
    buf[0x2352] = 0xFF; // unsupported
    let err = decoder::decode_range(&buf, 0x2352, 0x237E).expect_err("must fail");
    assert!(err.to_string().contains("unsupported opcode"));
}

// --- ZF=1 executable/reference path tests (no CALL) ---
// We build a ZF=1-only slice by removing the CALL+MOV AX,[86DC] path and keeping the taken-branch target.
// This is an explicit constrained harness for the documented ZF=1 case, not a claim about full function.

fn lower_zf1_slice() -> ir::IrProgram {
    // Decode full candidate, then keep only instructions on ZF=1 path: 0,1,2,5,6,7,8,9,10,11,12,13
    let decoded = decode_candidate_a().expect("decode");
    let keep: Vec<u16> = vec![0x2352,0x2355,0x235B,0x2363,0x2367,0x236A,0x236D,0x2371,0x2375,0x2378,0x237B,0x237E];
    let filtered: Vec<_> = decoded.into_iter().filter(|d| keep.contains(&d.offset)).collect();
    assert_eq!(filtered.len(), 12);
    ir::lower(&filtered).expect("lower")
}

#[derive(Clone, Debug)]
struct GuestState { ax:u16, ip:u16, sp:u16, zf:u8,sf:u8,pf:u8,cf:u8,of:u8, halted:bool, error:u16, mem:Vec<u8> }
impl GuestState {
    fn new() -> Self { Self{ax:0,ip:0,sp:0xFFFE,zf:0,sf:0,pf:0,cf:0,of:0,halted:false,error:0,mem:vec![0u8;0x10000]} }
    fn wr16(&mut self, addr:u16, v:u16){ let a=addr as usize; self.mem[a]=(v&0xFF) as u8; self.mem[a+1]=((v>>8)&0xFF) as u8; }
    fn rd16(&self, addr:u16)->u16{ let a=addr as usize; (self.mem[a] as u16) | ((self.mem[a+1] as u16)<<8) }
}

fn set_flags(s:&mut GuestState, v:u16){
    s.zf = if v==0 {1} else {0};
    s.sf = if (v&0x8000)!=0 {1} else {0};
    let p=(v as u8).count_ones();
    s.pf = if p%2==0 {1} else {0};
    s.cf=0; s.of=0;
}

// Small reference evaluator for TEST/ALU/MOV/JZ/RET subset ONLY (used in tests to validate ZF=1 vectors).
fn eval_zf1(program:&ir::IrProgram, s:&mut GuestState) {
    // map by offset
    use std::collections::BTreeMap;
    let mut map: BTreeMap<u16, &ir::IrInstr> = BTreeMap::new();
    for ins in &program.instrs { map.insert(ins.source_offset, ins); }
    let mut ip = program.start_offset;
    for _ in 0..100 {
        let ins = *map.get(&ip).expect("ip must be in program");
        s.ip = ins.source_offset;
        match ins.op {
            IrOp::MovAxImm16(v) => { s.ax=v; ip = ins.source_offset + ins.source_len; }
            IrOp::LoadAxMem16{addr} => { s.ax=s.rd16(addr); ip = ins.source_offset + ins.source_len; }
            IrOp::StoreAxMem16{addr} => { s.wr16(addr, s.ax); ip = ins.source_offset + ins.source_len; }
            IrOp::StoreImm16{addr, imm} => { s.wr16(addr, imm); ip = ins.source_offset + ins.source_len; }
            IrOp::StoreImm8{addr, imm} => { let a=addr as usize; s.mem[a]=imm; ip = ins.source_offset + ins.source_len; }
            IrOp::TestMemImm16{addr,imm} => { let tmp = s.rd16(addr) & imm; set_flags(s,tmp); ip = ins.source_offset + ins.source_len; }
            IrOp::OrAxMem16{addr} => { s.ax = s.ax | s.rd16(addr); set_flags(s,s.ax); ip = ins.source_offset + ins.source_len; }
            IrOp::XorAxMem16{addr} => { s.ax = s.ax ^ s.rd16(addr); set_flags(s,s.ax); ip = ins.source_offset + ins.source_len; }
            IrOp::AndAxMem16{addr} => { s.ax = s.ax & s.rd16(addr); set_flags(s,s.ax); ip = ins.source_offset + ins.source_len; }
            IrOp::Jz{target_offset, fallthrough_offset} => { ip = if s.zf==1 { target_offset } else { fallthrough_offset }; }
            IrOp::CallRel16{..} => { s.halted=true; s.error=1; return; }
            IrOp::RetNear => { let ret=s.rd16(s.sp); s.sp = s.sp.wrapping_add(2); s.ip=ret; s.halted=true; s.error=0; return; }
            IrOp::Cli => { /* iflag=0 */ ip = ins.source_offset + ins.source_len; }
            IrOp::Sti => { /* iflag=1, shadow */ ip = ins.source_offset + ins.source_len; }
            IrOp::Clc => { s.cf=0; ip = ins.source_offset + ins.source_len; }
            IrOp::Stc => { s.cf=1; ip = ins.source_offset + ins.source_len; }
            IrOp::MovRegImm16{..} | IrOp::LoadRegMem16{..} | IrOp::StoreRegMem16{..} | IrOp::MovRegReg16{..} => { panic!("generic reg16 op not supported in this tiny evaluator"); }
            IrOp::MovReg8Reg8{..} | IrOp::TestAlImm8{..} | IrOp::TestReg8Imm8{..} | IrOp::TestReg8Reg8{..} | IrOp::AndAlImm8{..} | IrOp::XorReg8Imm8{..} | IrOp::NotReg8{..} | IrOp::InAlDx | IrOp::OutDxAl => { panic!("8bit/io op not supported in this tiny evaluator"); }
            IrOp::Jne{..} | IrOp::Jcxz{..} | IrOp::Loope{..} | IrOp::Jmp{..} => { panic!("control-flow op not supported in this tiny evaluator"); }
            IrOp::CmpAxImm16{..} | IrOp::CmpAlImm8{..} | IrOp::TestAxImm16{..} | IrOp::MovReg8Imm8{..} => { panic!("cmp/test/mov8imm not supported in this tiny evaluator"); }
            IrOp::PushReg16{..} | IrOp::PopReg16{..} | IrOp::PushSeg{..} | IrOp::PopSeg{..} | IrOp::NotReg16{..} | IrOp::TestMem8Imm8{..} => { panic!("stack/not/testmem8 not supported in this tiny evaluator"); }
            IrOp::MovSregToReg16{..} | IrOp::MovReg16ToSreg{..} | IrOp::ShiftReg16Imm8{..} | IrOp::ShiftReg16Cl{..} | IrOp::ShiftReg8Imm8{..} | IrOp::ShiftReg8Cl{..} | IrOp::AluReg16Imm{..} | IrOp::AluReg8Imm{..} => { panic!("sreg/shift/aluimm not supported in this tiny evaluator"); }
            IrOp::LoadReg16Ea{..} | IrOp::StoreEaReg16{..} | IrOp::LoadReg8Ea{..} | IrOp::StoreEaReg8{..} | IrOp::StoreEaImm16{..} | IrOp::StoreEaImm8{..} | IrOp::LoadAlMem16{..} | IrOp::StoreMem16Al{..} => { panic!("ea mem ops not supported in this tiny evaluator"); }
            IrOp::TestEaReg8{..} | IrOp::TestReg16Reg16{..} | IrOp::TestEaReg16{..} => { panic!("test ea/reg16 not supported in this tiny evaluator"); }
            IrOp::TestEa16Imm16{..} | IrOp::TestEa8Imm8{..} | IrOp::NotEa16{..} | IrOp::NotEa8{..} => { panic!("test/not ea not supported in this tiny evaluator"); }
            IrOp::IncReg16{..} | IrOp::DecReg16{..} | IrOp::IncReg8{..} | IrOp::DecReg8{..} | IrOp::IncEa16{..} | IrOp::DecEa16{..} | IrOp::IncEa8{..} | IrOp::DecEa8{..} | IrOp::PushEa16{..} => { panic!("inc/dec/pushea not supported in this tiny evaluator"); }
            IrOp::AluReg16Reg16{..} | IrOp::AluEa16Reg16{..} | IrOp::AluReg16Ea16{..} | IrOp::AluAxImm16{..} => { panic!("alu rm16 not supported in this tiny evaluator"); }
            IrOp::AluReg8Reg8{..} | IrOp::AluEa8Reg8{..} | IrOp::AluReg8Ea8{..} | IrOp::AluAlImm8{..} => { panic!("alu rm8 not supported in this tiny evaluator"); }
            IrOp::IntImm8{..} | IrOp::CallFar{..} | IrOp::RetFar | IrOp::Iret | IrOp::Cld | IrOp::Std => { panic!("int/far/df not supported in this tiny evaluator"); }
            IrOp::LeaReg16Ea{..} => { panic!("lea not supported in this tiny evaluator"); }
            IrOp::Jcc{..} => { panic!("jcc not supported in this tiny evaluator"); }
            IrOp::StringOp{..} => { panic!("string op not supported in this tiny evaluator"); }
            IrOp::SegOverride{..} => { panic!("seg override not supported in this tiny evaluator"); }
            IrOp::Nop => {}
            IrOp::PushImm16{..} | IrOp::PushImm8{..} | IrOp::PopRm16Reg{..} | IrOp::PopRm16Mem{..} | IrOp::Loop{..}
            | IrOp::InAxDx | IrOp::OutDxAx | IrOp::InAlImm8{..} | IrOp::InAxImm8{..} | IrOp::OutImm8Al{..} | IrOp::OutImm8Ax{..}
            | IrOp::XchgReg8Reg8{..} | IrOp::XchgEa8Reg8{..}
            | IrOp::MovzxReg16Rm8Reg{..} | IrOp::MovzxReg16Rm8Mem{..} | IrOp::MovzxReg16Rm16Reg{..} | IrOp::MovzxReg16Rm16Mem{..}
            | IrOp::UnaryReg16{..} | IrOp::UnaryEa16{..} | IrOp::UnaryReg8{..} | IrOp::UnaryEa8{..}
            | IrOp::CallEa16{..} | IrOp::CallReg16{..} | IrOp::JmpEa16{..} | IrOp::JmpReg16{..} | IrOp::Movs{..} | IrOp::Stos{..} | IrOp::Lods{..} | IrOp::Scas{..} | IrOp::Cmps{..} | IrOp::Les{..} | IrOp::Lds{..} | IrOp::ImulRegRegImm16{..} | IrOp::ImulRegEaImm16{..} | IrOp::ImulRegReg16{..} | IrOp::ImulRegEa16{..} | IrOp::Cbw | IrOp::Cwd | IrOp::MovsxReg16Rm8Reg{..} | IrOp::MovsxReg16Rm8Mem{..} | IrOp::MovsxReg16Rm16Reg{..} | IrOp::MovsxReg16Rm16Mem{..} | IrOp::XchgReg16Reg16{..} | IrOp::XchgEa16Reg16{..} | IrOp::Lahf | IrOp::Sahf | IrOp::Cmc | IrOp::Xlat | IrOp::Leave | IrOp::Pushf | IrOp::Popf | IrOp::Aam{..} | IrOp::Aad{..} | IrOp::Pusha | IrOp::Popa | IrOp::Wait | IrOp::Hlt | IrOp::Loopne{..} | IrOp::RetImm16{..} | IrOp::CallFarConst{..} | IrOp::ShiftEa16Imm8{..} | IrOp::ShiftEa16Cl{..} | IrOp::ShiftEa8Imm8{..} | IrOp::ShiftEa8Cl{..} | IrOp::AluEa16Imm{..} | IrOp::AluEa8Imm{..} | IrOp::MovEa16ToSreg{..} | IrOp::MovSregToEa16{..} => { panic!("unsupported op in tiny evaluator"); }
            IrOp::Unsupported{name} => { panic!("unsupported op in tiny evaluator: {name}"); }
        }
    }
    panic!("did not halt");
}

fn run_zf1_case(mem86da:u16, mem86de:u16, mem03ba:u16, mem03b6_init:u16) -> GuestState {
    let prog = lower_zf1_slice();
    let mut s = GuestState::new();
    s.sp = 0xFFFE;
    s.wr16(s.sp, 0x1234); // return address
    s.wr16(0x86DA, mem86da);
    s.wr16(0x86DC, 0xDEAD); // irrelevant on ZF=1
    s.wr16(0x86DE, mem86de);
    s.wr16(0x03BA, mem03ba);
    s.wr16(0x03B6, mem03b6_init);
    s.wr16(0x03B8, 0xBEEF);
    eval_zf1(&prog, &mut s);
    s
}

#[test]
fn vector_case1_zf1() {
    let s = run_zf1_case(0x0000, 0x0000, 0x0000, 0xFFFF);
    assert!(s.halted); assert_eq!(s.error,0);
    assert_eq!(s.ax,0x0000); assert_eq!(s.rd16(0x03B6),0x0000); assert_eq!(s.rd16(0x03B8),0x0000); assert_eq!(s.rd16(0x03BA),0x0000);
    assert_eq!((s.zf,s.sf,s.pf,s.cf,s.of),(1,0,1,0,0));
    assert_eq!(s.ip,0x1234); assert_eq!(s.sp,0x0000);
}

#[test]
fn vector_case2_zf1() {
    let s = run_zf1_case(0x0000, 0x1234, 0xFFFF, 0x0000);
    assert!(s.halted); assert_eq!(s.error,0);
    assert_eq!(s.ax,0x1234); assert_eq!(s.rd16(0x03B6),0x1234); assert_eq!(s.rd16(0x03B8),0x0000); assert_eq!(s.rd16(0x03BA),0x1234);
    assert_eq!((s.zf,s.sf,s.pf,s.cf,s.of),(1,0,1,0,0));
    assert_eq!(s.ip,0x1234);
}

#[test]
fn vector_case3_zf1() {
    let s = run_zf1_case(0x0000, 0xAAAA, 0x5555, 0x0000);
    assert!(s.halted); assert_eq!(s.error,0);
    assert_eq!(s.ax,0xAAAA); assert_eq!(s.rd16(0x03B6),0xAAAA); assert_eq!(s.rd16(0x03B8),0xAAAA); assert_eq!(s.rd16(0x03BA),0xAAAA);
    assert_eq!((s.zf,s.sf,s.pf,s.cf,s.of),(0,1,1,0,0));
    assert_eq!(s.ip,0x1234);
}

#[test]
fn vector_case4_zf0_is_blocked_by_unresolved_call() {
    // Full candidate includes CALL; AOT codegen must fail fast (no fake semantics).
    let irp = lower_candidate_a().expect("lower");
    let err = codegen_c::generate_c(&irp, &codegen_c::CodegenOptions::default()).unwrap_err();
    assert!(err.to_string().contains("CALL"));
    // Also prove the path is taken dynamically when ZF=0.
    let mut s = GuestState::new();
    s.sp=0xFFFE; s.wr16(s.sp,0x1234);
    s.wr16(0x86DA, 0x0001); // ZF=0
    s.wr16(0x86DE,0xAAAA); s.wr16(0x03BA,0x5555);
    eval_zf1(&irp, &mut s); // reference evaluator hits CALL and halts with error
    assert!(s.halted);
    assert_eq!(s.error, 1, "must fail fast on unresolved CALL");
}





#[test]
fn emit_aarch64_ret_near_wraps_ss_offset_and_sp() {
    let program = ir::IrProgram {
        start_offset: 0x2000,
        instrs: vec![
            ir::IrInstr { source_offset: 0x2000, source_len: 1, op: IrOp::RetNear },
        ],
    };
    let opts = codegen_aarch64::AArch64Options {
        entry_offset: 0x2000,
        ..Default::default()
    };
    let asm = codegen_aarch64::generate_aarch64(&program, &opts).expect("emit RET");
    assert!(asm.contains("b .Lloc_2000"));
    assert!(asm.contains("ldrh w9, [x19, #24] // SS"));
    assert!(asm.contains("ldrh w10, [x19, #14] // SP"));
    assert!(asm.contains("add w11, w10, #1"));
    assert!(asm.contains("uxth w11, w11"), "second stack-byte offset must wrap at 16 bits");
    assert!(asm.contains("add w10, w10, #2"));
    assert!(asm.contains("uxth w10, w10"), "SP after RET must wrap at 16 bits");
    assert!(asm.contains("and w13, w13, #0xFFFFF"), "second byte must wrap on the 20-bit bus");
}
