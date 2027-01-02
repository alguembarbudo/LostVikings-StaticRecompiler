//! Strict, read-only DOS MZ parser. Relocations are reported, never applied.
use std::fmt;

const MZ_HEADER_MIN: usize = 0x1C;
const PAGE_SIZE: usize = 512;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MzHeader {
    pub bytes_last_page: u16,
    pub pages: u16,
    pub relocation_count: u16,
    pub header_paragraphs: u16,
    pub min_alloc: u16,
    pub max_alloc: u16,
    pub initial_ss: u16,
    pub initial_sp: u16,
    pub checksum: u16,
    pub initial_ip: u16,
    pub initial_cs: u16,
    pub relocation_table_offset: u16,
    pub overlay_number: u16,
    pub declared_file_size: usize,
    pub header_size: usize,
    pub load_image_size: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Relocation {
    pub offset: u16,
    pub segment: u16,
    /// Linear byte offset within the loaded image: segment * 16 + offset.
    pub target_load_offset: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MzImage<'a> {
    pub header: MzHeader,
    pub load_image: &'a [u8],
    pub relocations: Vec<Relocation>,
}

/// Compatibility view used by the existing discovery CLI.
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
pub enum MzError {
    TruncatedHeader { actual: usize },
    BadSignature { actual: u16 },
    InvalidPageCount,
    HeaderOutsideFile { header_size: usize, file_size: usize },
    DeclaredSizeMismatch { declared: usize, actual: usize },
    RelocationTableOutsideHeader { start: usize, end: usize, header_size: usize },
    RelocationTargetOutsideImage { index: usize, target: usize, image_size: usize },
    ArithmeticOverflow,
}
impl fmt::Display for MzError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{self:?}") }
}
impl std::error::Error for MzError {}

fn word(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}

/// Parse a complete MZ file. Declared size must match exactly; malformed
/// relocation tables and relocation words outside the load image are rejected.
pub fn parse_mz(file: &[u8]) -> Result<MzImage<'_>, MzError> {
    if file.len() < MZ_HEADER_MIN {
        return Err(MzError::TruncatedHeader { actual: file.len() });
    }
    let signature = word(file, 0);
    if signature != 0x5A4D { return Err(MzError::BadSignature { actual: signature }); }
    let bytes_last_page = word(file, 2);
    let pages = word(file, 4);
    if pages == 0 || bytes_last_page >= PAGE_SIZE as u16 {
        return Err(MzError::InvalidPageCount);
    }
    let declared_file_size = if bytes_last_page == 0 {
        (pages as usize).checked_mul(PAGE_SIZE)
    } else {
        (pages as usize).checked_sub(1)
            .and_then(|n| n.checked_mul(PAGE_SIZE))
            .and_then(|n| n.checked_add(bytes_last_page as usize))
    }.ok_or(MzError::ArithmeticOverflow)?;
    let relocation_count = word(file, 6);
    let header_paragraphs = word(file, 8);
    let header_size = (header_paragraphs as usize).checked_mul(16).ok_or(MzError::ArithmeticOverflow)?;
    if header_size < MZ_HEADER_MIN || header_size > file.len() {
        return Err(MzError::HeaderOutsideFile { header_size, file_size: file.len() });
    }
    if declared_file_size != file.len() {
        return Err(MzError::DeclaredSizeMismatch { declared: declared_file_size, actual: file.len() });
    }
    let relocation_table_offset = word(file, 0x18) as usize;
    let relocation_end = relocation_table_offset
        .checked_add((relocation_count as usize).checked_mul(4).ok_or(MzError::ArithmeticOverflow)?)
        .ok_or(MzError::ArithmeticOverflow)?;
    if (relocation_count != 0 && relocation_table_offset < MZ_HEADER_MIN) || relocation_end > header_size {
        return Err(MzError::RelocationTableOutsideHeader {
            start: relocation_table_offset, end: relocation_end, header_size,
        });
    }
    let load_image = &file[header_size..declared_file_size];
    let load_image_size = load_image.len();
    let mut relocations = Vec::with_capacity(relocation_count as usize);
    for index in 0..relocation_count as usize {
        let at = relocation_table_offset + index * 4;
        let offset = word(file, at);
        let segment = word(file, at + 2);
        let target_load_offset = (segment as usize).checked_mul(16)
            .and_then(|n| n.checked_add(offset as usize))
            .ok_or(MzError::ArithmeticOverflow)?;
        if target_load_offset.checked_add(2).ok_or(MzError::ArithmeticOverflow)? > load_image_size {
            return Err(MzError::RelocationTargetOutsideImage {
                index, target: target_load_offset, image_size: load_image_size,
            });
        }
        relocations.push(Relocation { offset, segment, target_load_offset });
    }
    Ok(MzImage {
        header: MzHeader {
            bytes_last_page, pages, relocation_count, header_paragraphs,
            min_alloc: word(file, 0x0A), max_alloc: word(file, 0x0C),
            initial_ss: word(file, 0x0E), initial_sp: word(file, 0x10),
            checksum: word(file, 0x12), initial_ip: word(file, 0x14),
            initial_cs: word(file, 0x16), relocation_table_offset: relocation_table_offset as u16,
            overlay_number: word(file, 0x1A), declared_file_size, header_size, load_image_size,
        },
        load_image,
        relocations,
    })
}

pub fn parse_header(bytes: &[u8]) -> Result<MzInfo, MzError> {
    if bytes.len() < MZ_HEADER_MIN {
        return Err(MzError::TruncatedHeader { actual: bytes.len() });
    }
    let signature = word(bytes, 0);
    if signature != 0x5A4D { return Err(MzError::BadSignature { actual: signature }); }
    Ok(MzInfo {
        header_size: (word(bytes, 8) as usize) * 16,
        cs: word(bytes, 0x16),
        ip: word(bytes, 0x14),
        ss: word(bytes, 0x0E),
        sp: word(bytes, 0x10),
        reloc_count: word(bytes, 0x06),
        reloc_table_off: word(bytes, 0x18),
    })
}
pub fn load_image(bytes: &[u8]) -> Result<(MzInfo, Vec<u8>), MzError> {
    let image = parse_mz(bytes)?;
    let info = MzInfo {
        header_size: image.header.header_size,
        cs: image.header.initial_cs,
        ip: image.header.initial_ip,
        ss: image.header.initial_ss,
        sp: image.header.initial_sp,
        reloc_count: image.header.relocation_count,
        reloc_table_off: image.header.relocation_table_offset,
    };
    Ok((info, image.load_image.to_vec()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn synthetic_mz() -> Vec<u8> {
        // 64-byte header + 32-byte load image = 96-byte, one-page MZ file.
        let mut f = vec![0u8; 96];
        f[0..2].copy_from_slice(&0x5A4Du16.to_le_bytes());
        f[2..4].copy_from_slice(&96u16.to_le_bytes());
        f[4..6].copy_from_slice(&1u16.to_le_bytes());
        f[6..8].copy_from_slice(&1u16.to_le_bytes());
        f[8..10].copy_from_slice(&4u16.to_le_bytes());
        f[0x0E..0x10].copy_from_slice(&2u16.to_le_bytes());
        f[0x10..0x12].copy_from_slice(&0x100u16.to_le_bytes());
        f[0x18..0x1A].copy_from_slice(&0x1Cu16.to_le_bytes());
        f[0x1C..0x1E].copy_from_slice(&4u16.to_le_bytes()); // offset 4\n        f[0x1E..0x20].copy_from_slice(&0u16.to_le_bytes()); // segment 0
        f[68..70].copy_from_slice(&0x1234u16.to_le_bytes());
        f
    }

    #[test]
    fn parses_load_image_entry_stack_and_relocation() {
        let file = synthetic_mz();
        let mz = parse_mz(&file).unwrap();
        assert_eq!(mz.header.header_size, 64);
        assert_eq!(mz.header.load_image_size, 32);
        assert_eq!((mz.header.initial_cs, mz.header.initial_ip), (0, 0));
        assert_eq!((mz.header.initial_ss, mz.header.initial_sp), (2, 0x100));
        assert_eq!(mz.relocations, vec![Relocation { offset: 4, segment: 0, target_load_offset: 4 }]);
        assert_eq!(&mz.load_image[4..6], &[0x34, 0x12]);
    }

    #[test]
    fn header_only_compatibility_parser_accepts_header_prefix() {
        let file = synthetic_mz();
        let info = parse_header(&file[..MZ_HEADER_MIN]).unwrap();
        assert_eq!(info.header_size, 64);
        assert_eq!(info.reloc_count, 1);
    }
    #[test]
    fn rejects_bad_signature_and_relocation_table_outside_header() {
        let mut file = synthetic_mz();
        file[0] = 0;
        assert!(matches!(parse_mz(&file), Err(MzError::BadSignature { .. })));
        let mut file = synthetic_mz();
        file[0x18..0x1A].copy_from_slice(&0x3Fu16.to_le_bytes());
        assert!(matches!(parse_mz(&file), Err(MzError::RelocationTableOutsideHeader { .. })));
    }

    #[test]
    fn rejects_invalid_page_bytes_and_declared_size_mismatch() {
        let mut file = synthetic_mz();
        file[2..4].copy_from_slice(&512u16.to_le_bytes());
        assert!(matches!(parse_mz(&file), Err(MzError::InvalidPageCount)));
        let mut file = synthetic_mz();
        file[2..4].copy_from_slice(&95u16.to_le_bytes());
        assert!(matches!(parse_mz(&file), Err(MzError::DeclaredSizeMismatch { .. })));
    }

    #[test]
    fn rejects_relocation_word_outside_load_image() {
        let mut file = synthetic_mz();
        file[0x1C..0x1E].copy_from_slice(&31u16.to_le_bytes());
        assert!(matches!(parse_mz(&file), Err(MzError::RelocationTargetOutsideImage { .. })));
    }
}
