pub mod codegen_aarch64;
pub mod codegen_c;
pub mod decoder;
pub mod ir;

pub const CANDIDATE_A_START: u16 = 0x2352;
pub const CANDIDATE_A_END: u16 = 0x237E;
pub const CANDIDATE_A_BYTES: &[u8] = &[
    0xB8, 0x00, 0x00, // MOV AX,0
    0xF7, 0x06, 0xDA, 0x86, 0xFF, 0xFF, // TEST word ptr [0x86DA],0xFFFF
    0x74, 0x06, // JZ +6 -> 0x2363
    0xE8, 0x98, 0x0B, // CALL rel16 -> 0x2EF8
    0xA1, 0xDC, 0x86, // MOV AX,[0x86DC]
    0x0B, 0x06, 0xDE, 0x86, // OR AX,[0x86DE]
    0xA3, 0xB6, 0x03, // MOV [0x03B6],AX
    0xA1, 0xB6, 0x03, // MOV AX,[0x03B6]
    0x33, 0x06, 0xBA, 0x03, // XOR AX,[0x03BA]
    0x23, 0x06, 0xB6, 0x03, // AND AX,[0x03B6]
    0xA3, 0xB8, 0x03, // MOV [0x03B8],AX
    0xA1, 0xB6, 0x03, // MOV AX,[0x03B6]
    0xA3, 0xBA, 0x03, // MOV [0x03BA],AX
    0xC3, // RET
];

pub fn decode_candidate_a() -> Result<Vec<decoder::DecodedInstr>, decoder::DecodeError> {
    // decode using a buffer placed at start offset
    let mut buf = vec![0u8; (CANDIDATE_A_END as usize) + 2];
    let start = CANDIDATE_A_START as usize;
    buf[start..start + CANDIDATE_A_BYTES.len()].copy_from_slice(CANDIDATE_A_BYTES);
    decoder::decode_range(&buf, CANDIDATE_A_START, CANDIDATE_A_END)
}

pub fn lower_candidate_a() -> Result<ir::IrProgram, String> {
    let decoded = decode_candidate_a().map_err(|e| e.to_string())?;
    ir::lower(&decoded).map_err(|e| e.to_string())
}
