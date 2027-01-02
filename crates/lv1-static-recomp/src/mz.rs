use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MzInfo {
    pub header_size: usize,
    pub cs: u16,
    pub ip: u16,
    pub ss: u16,
    pub sp: u16,
    pub reloc_count: u16,
    pub reloc_table_off: u16,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MzError { pub reason: String }
impl fmt::Display for MzError { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "mz error: {}", self.reason) } }
impl std::error::Error for MzError {}

fn u16le(b: &[u8], off: usize) -> Result<u16, MzError> {
    if off+2 > b.len() { return Err(MzError{reason:"truncated header".into()}); }
    Ok(u16::from_le_bytes([b[off], b[off+1]]))
}

pub fn parse_header(bytes: &[u8]) -> Result<MzInfo, MzError> {
    if bytes.len() < 0x1C || &bytes[0..2] != b"MZ" { return Err(MzError{reason:"missing MZ signature".into()}); }
    let paragraphs = u16le(bytes, 8)?;
    let header_size = (paragraphs as usize) * 16;
    Ok(MzInfo {
        header_size,
        cs: u16le(bytes, 0x16)?,
        ip: u16le(bytes, 0x14)?,
        ss: u16le(bytes, 0x0E)?,
        sp: u16le(bytes, 0x10)?,
        reloc_count: u16le(bytes, 0x06)?,
        reloc_table_off: u16le(bytes, 0x18)?,
    })
}

pub fn load_image(bytes: &[u8]) -> Result<(MzInfo, Vec<u8>), MzError> {
    let info = parse_header(bytes)?;
    if info.header_size > bytes.len() { return Err(MzError{reason:"header beyond file size".into()}); }
    let header_size = info.header_size;
    Ok((info, bytes[header_size..].to_vec()))
}
