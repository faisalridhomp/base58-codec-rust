//! Base58 encoding/decoding using the Bitcoin alphabet.
//!
//! The alphabet deliberately excludes `0`, `O`, `I`, and `l` to avoid
//! visual ambiguity. Leading zero bytes encode as leading `1` characters,
//! which is how addresses such as Solana's System Program
//! (`11111111111111111111111111111111`, 32 zero bytes) get their form.

/// Bitcoin Base58 alphabet.
pub const ALPHABET: &[u8; 58] = b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeError {
    /// A character that is not in the Base58 alphabet.
    InvalidCharacter(char),
}

impl std::fmt::Display for DecodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DecodeError::InvalidCharacter(c) => {
                write!(f, "invalid base58 character: {c:?}")
            }
        }
    }
}

impl std::error::Error for DecodeError {}

fn alphabet_index(byte: u8) -> Option<u8> {
    ALPHABET.iter().position(|&b| b == byte).map(|i| i as u8)
}

/// Encode raw bytes as Base58. Empty input encodes to an empty string.
pub fn encode(input: &[u8]) -> String {
    if input.is_empty() {
        return String::new();
    }
    let leading_zeros = input.iter().take_while(|&&b| b == 0).count();

    // Convert base-256 digits to base-58 digits (little-endian accumulator).
    let mut digits: Vec<u8> = Vec::new();
    for &byte in &input[leading_zeros..] {
        let mut carry = byte as u32;
        for digit in digits.iter_mut() {
            carry += (*digit as u32) << 8;
            *digit = (carry % 58) as u8;
            carry /= 58;
        }
        while carry > 0 {
            digits.push((carry % 58) as u8);
            carry /= 58;
        }
    }

    let mut out = String::with_capacity(leading_zeros + digits.len());
    out.extend(std::iter::repeat_n('1', leading_zeros));
    for &digit in digits.iter().rev() {
        out.push(ALPHABET[digit as usize] as char);
    }
    out
}

/// Decode a Base58 string back to raw bytes.
///
/// Rejects any character outside the alphabet (including `0`, `O`, `I`, `l`
/// and whitespace) instead of silently skipping it.
pub fn decode(input: &str) -> Result<Vec<u8>, DecodeError> {
    if input.is_empty() {
        return Ok(Vec::new());
    }
    let leading_ones = input.bytes().take_while(|&b| b == b'1').count();

    // Convert base-58 digits to base-256 digits (little-endian accumulator).
    let mut bytes: Vec<u8> = Vec::new();
    for ch in input.chars() {
        let value = if ch.is_ascii() {
            alphabet_index(ch as u8)
        } else {
            None
        }
        .ok_or(DecodeError::InvalidCharacter(ch))?;
        let mut carry = value as u32;
        for byte in bytes.iter_mut() {
            carry += (*byte as u32) * 58;
            *byte = (carry & 0xff) as u8;
            carry >>= 8;
        }
        while carry > 0 {
            bytes.push((carry & 0xff) as u8);
            carry >>= 8;
        }
    }

    let mut out = vec![0u8; leading_ones];
    out.extend(bytes.iter().rev());
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bitcoin_wiki_vectors() {
        // Test vectors from the Bitcoin wiki "Base58Check encoding" page.
        let vectors: &[(&[u8], &str)] = &[
            (b"", ""),
            (b"a", "2g"),
            (b"bbb", "a3gV"),
            (b"ccc", "aPEr"),
            (b"simply a long string", "2cFupjhnEsSn59qHXstmK2ffpLv2"),
            (b"Hello World!", "2NEpo7TZRRrLZSi2U"),
        ];
        for (raw, encoded) in vectors {
            assert_eq!(encode(raw), *encoded, "encode {raw:?}");
            assert_eq!(decode(encoded).unwrap(), *raw, "decode {encoded}");
        }
    }

    #[test]
    fn leading_zero_bytes_become_ones() {
        assert_eq!(encode(b"\x00\x00Hello World!"), "112NEpo7TZRRrLZSi2U");
        assert_eq!(
            decode("112NEpo7TZRRrLZSi2U").unwrap(),
            b"\x00\x00Hello World!"
        );
        assert_eq!(encode(&[0u8; 32]), "11111111111111111111111111111111");
    }

    #[test]
    fn solana_known_addresses() {
        // System Program: 32 zero bytes.
        let system = "11111111111111111111111111111111";
        assert_eq!(decode(system).unwrap(), vec![0u8; 32]);
        assert_eq!(encode(&[0u8; 32]), system);

        // SPL Token program and Wrapped SOL mint: known 32-byte addresses
        // that must round-trip exactly.
        for addr in [
            "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA",
            "So11111111111111111111111111111111111111112",
        ] {
            let raw = decode(addr).unwrap();
            assert_eq!(raw.len(), 32, "{addr} should decode to 32 bytes");
            assert_eq!(encode(&raw), addr);
        }
    }

    #[test]
    fn rejects_characters_outside_alphabet() {
        for bad in ["0", "O", "I", "l", "2NEpo7TZRRrLZSi2U ", "hello!"] {
            assert!(
                matches!(decode(bad), Err(DecodeError::InvalidCharacter(_))),
                "{bad:?} should be rejected"
            );
        }
    }

    #[test]
    fn roundtrip_arbitrary_bytes() {
        let data: Vec<u8> = (0u8..=255).collect();
        assert_eq!(decode(&encode(&data)).unwrap(), data);
    }
}
