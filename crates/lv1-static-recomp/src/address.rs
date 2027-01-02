//! Explicit real-mode code addresses and near-control-flow arithmetic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CodeAddress {
    pub cs: u16,
    pub ip: u16,
}

impl CodeAddress {
    pub const fn new(cs: u16, ip: u16) -> Self { Self { cs, ip } }

    /// Physical/load-image byte coordinate for this segment:offset pair.
    /// This is the unwrapped real-mode sum; A20 behavior is outside this type.
    pub const fn linear_load_offset(self) -> usize {
        ((self.cs as usize) << 4) + self.ip as usize
    }

    /// Return the near relative-8 target, preserving 16-bit IP wrap.
    pub const fn near_rel8(self, instruction_len: u16, displacement: i8) -> Self {
        Self {
            cs: self.cs,
            ip: self.ip.wrapping_add(instruction_len)
                .wrapping_add(displacement as i16 as u16),
        }
    }

    /// Return the near relative-16 target, preserving 16-bit IP wrap.
    pub const fn near_rel16(self, instruction_len: u16, displacement: i16) -> Self {
        Self {
            cs: self.cs,
            ip: self.ip.wrapping_add(instruction_len)
                .wrapping_add(displacement as u16),
        }
    }

    /// Return the load-image coordinate only when the address is backed by
    /// the supplied image. Does not truncate to the legacy u16 decoder range.
    pub const fn checked_load_offset(self, image_len: usize) -> Option<usize> {
        let offset = self.linear_load_offset();
        if offset < image_len { Some(offset) } else { None }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_segment_offset_without_u16_truncation() {
        let address = CodeAddress::new(0x184E, 0x1234);
        assert_eq!(address.linear_load_offset(), 0x19714);
        assert_eq!(address.checked_load_offset(0x22990), Some(0x19714));
        assert_eq!(address.checked_load_offset(0x10000), None);
    }

    #[test]
    fn near_relative_targets_keep_cs_and_wrap_ip() {
        let address = CodeAddress::new(0x1234, 0xFFFF);
        assert_eq!(address.near_rel8(2, 1), CodeAddress::new(0x1234, 2));
        assert_eq!(CodeAddress::new(0x2222, 0x0100).near_rel16(3, -4),
                   CodeAddress::new(0x2222, 0x00FF));
    }
}
