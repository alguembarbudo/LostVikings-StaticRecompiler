use lv1_static_recomp::decoder::{decode_one, Instr};
use lv1_static_recomp::ir::{lower, IrOp};

// Teste para NOP (0x90) - instrução de 1 byte
#[test]
fn test_nop() {
    // Create buffer with just NOP at offset 0
    let bytes: Vec<u8> = vec![0x90]; // Just NOP
    
    // Decode NOP at offset 0 (single instruction)
    let d = decode_one(&bytes, 0).unwrap();
    assert!(matches!(d.instr, Instr::Nop));
    
    let ir = lower(&[d]).unwrap();
    assert!(matches!(ir.instrs[0].op, IrOp::Nop));
}

// Teste para INC AX (0x40) - instrução de 1 byte  
#[test]
fn test_inc() {
    // Create buffer with just INC at offset 0
    let bytes: Vec<u8> = vec![0x40]; // Just INC AX
    
    // Decode INC at offset 0 (single instruction)
    let d = decode_one(&bytes, 0).unwrap();
    assert!(matches!(d.instr, Instr::IncReg16 { reg: lv1_static_recomp::decoder::X86Reg16::AX }));
    
    let _ir = lower(&[d]).unwrap();
}

// Teste para JMP rel16 (0xE9) - instrução de 5 bytes  
#[test]
fn test_jmp_rel16() {
    // Create buffer with just JMP +0xFF at offset 0
    let bytes: Vec<u8> = vec![0xE9, 0x00, 0xFF]; // Just JMP -4096 in LE
    
    // Decode JMP at offset 0 (single instruction)
    let d = decode_one(&bytes, 0).unwrap();
    
    // In LE byte order: disp=FFFE (-2) or similar depending on bytes
    assert!(matches!(d.instr, Instr::JmpRel16 { disp: _, target: _ }));
    
    let ir = lower(&[d]).unwrap();
    assert!(matches!(ir.instrs[0].op, IrOp::Jmp { target_offset: _ }));
}

// Teste para JZ rel8 (0x74) - instrução de 3 bytes  
#[test]
fn test_jcc_rel8() {
    // Create buffer with just JZ +5 at offset 0
    let bytes: Vec<u8> = vec![0x74, 0x05]; // Just JZ +5
    
    // Decode JZ at offset 0 (single instruction)
    let d = decode_one(&bytes, 0).unwrap();
    
    println!("JZ decoded as: {:?}", d.instr);
    
    let _ir = lower(&[d]).unwrap();
}

// Teste para PUSH imm16 (0x68) - instrução de 3 bytes  
#[test]
fn test_push_pop() {
    // Create buffer with just PUSH at offset 0
    let bytes: Vec<u8> = vec![0x68, 0x00, 0x10]; // Just PUSH
    
    // Decode PUSH at offset 0 (single instruction) - LE byte order
    let d = decode_one(&bytes, 0).unwrap();
    
    // In LE format: imm is interpreted from bytes[1] and bytes[2]
    assert!(matches!(d.instr, Instr::PushImm16 { imm: _ }));
    
    let _ir = lower(&[d]).unwrap();
}

// Teste para LOOP rel8 (0xE2) - instrução de 3 bytes
#[test]
fn test_loop_rel8() {
    // Create buffer with just LOOP +5 at offset 0
    let bytes: Vec<u8> = vec![0xE2, 0x05]; // Just LOOP +5
    
    // Decode LOOP at offset 0 (single instruction)
    let d = decode_one(&bytes, 0).unwrap();
    
    println!("LOOP decoded as: {:?}", d.instr);
    
    let _ir = lower(&[d]).unwrap();
}

// Teste para XCHG r/m16,r16 (0x87 + modrm)
#[test]
fn test_xchg_r16_rm16() {
    // 0x87 0xC1 => XCHG CX, AX (mod=11 reg=AX rm=CX)
    let bytes: Vec<u8> = vec![0x87, 0xC1];
    let d = decode_one(&bytes, 0).unwrap();
    assert!(matches!(d.instr, Instr::XchgRm16Reg16 { .. }));
    let ir = lower(&[d]).unwrap();
    assert!(matches!(ir.instrs[0].op, IrOp::XchgReg16Reg16 { .. }));
}

// Teste para IN AL,imm8 (0xE4) - instrução de 3 bytes
#[test]
fn test_in_out() {
    // Create buffer with just IN AL,0x30 at offset 0
    let bytes: Vec<u8> = vec![0xE4, 0x30]; // Just IN AL,0x30
    
    // Decode IN at offset 0 (single instruction)
    let d = decode_one(&bytes, 0).unwrap();
    assert!(matches!(d.instr, Instr::InAlImm8 { imm: 0x30 }));
    
    let _ir = lower(&[d]).unwrap();
}

// Teste para MOVZX r16,r/m16 (0x0F B7)
#[test]
fn test_movzx_b7() {
    // 0x0F B7 C3 => MOVZX AX, BX (mod=11 reg=AX rm=BX)
    let bytes: Vec<u8> = vec![0x0F, 0xB7, 0xC3];
    let d = decode_one(&bytes, 0).unwrap();
    assert!(matches!(d.instr, Instr::MovzxReg16Rm16 { dst: lv1_static_recomp::decoder::X86Reg16::AX, .. }));
    let _ir = lower(&[d]).unwrap();
}

// Teste para LES r16,m16:16 (0xC4)
#[test]
fn test_les() {
    // 0xC4 0x1E 0x34 0x12 => LES BX, [0x1234] (mod=00 reg=BX rm=110 disp16)
    let bytes: Vec<u8> = vec![0xC4, 0x1E, 0x34, 0x12];
    let d = decode_one(&bytes, 0).unwrap();
    match d.instr {
        Instr::Les { .. } => {}
        other => panic!("expected LES, got {other:?}"),
    }
    let ir = lower(&[d]).unwrap();
    assert!(matches!(ir.instrs[0].op, IrOp::Les { .. }));
}

// Teste para MOVSB (0xA4) - instrução de 1 byte  
#[test]
fn test_string_ops() {
    // Create buffer with just MOVSB at offset 0
    let bytes: Vec<u8> = vec![0xA4]; // Just MOVSB
    
    // Decode MOVSB at offset 0 (single instruction)
    let d = decode_one(&bytes, 0).unwrap();
    
    println!("MOVSB decoded as: {:?}", d.instr);
    
    assert!(matches!(d.instr, Instr::Movsb));
    
    let _ir = lower(&[d]).unwrap();
}

// Teste para REP MOVSB (0xF3 A4) - instrução de 3 bytes com prefix  
#[test]
fn test_rep_string_ops() {
    // Create buffer with just REP MOVSB at offset 0
    let bytes: Vec<u8> = vec![0xF3, 0xA4]; // Just REP MOVSB
    
    // Decode REP MOVSB at offset 0 (single instruction)
    let d = decode_one(&bytes, 0).unwrap();
    
    println!("REP MOVSB decoded as: {:?}", d.instr);
    
    assert!(matches!(d.instr, Instr::RepMovsb));
    
    let _ir = lower(&[d]).unwrap();
}

// Teste para ADD r/m16,imm8 (0x83 /0)
#[test]
fn test_add_imm() {
    // 0x83 C0 10 => ADD AX, 0x10
    let bytes: Vec<u8> = vec![0x83, 0xC0, 0x10];
    let d = decode_one(&bytes, 0).unwrap();
    assert!(matches!(d.instr, Instr::AluRm16Imm { .. }));
    let _ir = lower(&[d]).unwrap();
}
