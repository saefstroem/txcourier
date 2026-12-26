pub const IDENTIFIER_LEN: usize = 1;

/// Chain identifiers for different blockchain networks
const ETHEREUM: u8 = 0x37;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Chain {
    Ethereum,
}

impl Chain {
    pub const fn identifier(self) -> u8 {
        match self {
            Self::Ethereum => ETHEREUM,
        }
    }

    /// Tag a payload with the chain identifier at the beginning
    pub fn tag(self, payload: &[u8], out: &mut [u8]) -> Option<usize> {
        let (identifier, rest) = out.split_first_mut()?;
        rest.get_mut(..payload.len())?.copy_from_slice(payload);
        *identifier = self.identifier();
        Some(IDENTIFIER_LEN + payload.len())
    }

    /// Split a stored payload into its chain identifier and the remaining payload
    pub fn split(stored: &[u8]) -> Option<(Self, &[u8])> {
        match stored.split_first()? {
            (&ETHEREUM, payload) => Some((Self::Ethereum, payload)),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Chain;

    #[test]
    fn the_identifier_leads_the_stored_payload_and_its_byte_is_pinned() {
        let mut out = [0u8; 3];
        assert_eq!(Chain::Ethereum.tag(&[0xAA, 0xBB], &mut out), Some(3));
        assert_eq!(out, [0x37, 0xAA, 0xBB]);
        let split = Chain::split(&out);
        assert_eq!(split, Some((Chain::Ethereum, &[0xAA, 0xBB][..])));
        assert_eq!(Chain::Ethereum.tag(&[0xAA; 3], &mut out), None);
    }

    #[test]
    fn every_other_first_byte_is_refused() {
        for byte in 0u8..=0xFF {
            let known = byte == 0x37;
            assert_eq!(Chain::split(&[byte, 0xAA]).is_some(), known, "{byte:#04x}");
        }
        assert_eq!(Chain::split(&[]), None);
    }
}
