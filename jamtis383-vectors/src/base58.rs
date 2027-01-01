//! Monero chunked base58 encoding/decoding (Jamtis-383 section 3.5).
//! Each 8-byte block encodes to 11 base58 characters; decoders MUST reject any
//! 11-character chunk that overflows `u64::MAX` (`2^64 - 1`).

const ALPHABET: &[u8; 58] = b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Base58Error {
    InvalidLength,
    InvalidCharacter(u8),
    ChunkOverflow,
}

fn char_to_val(c: u8) -> Option<u64> {
    ALPHABET.iter().position(|&b| b == c).map(|i| i as u64)
}

/// Encode a byte slice whose length is a multiple of 8 bytes into 11-char chunks.
pub fn encode_blocks_8(data: &[u8]) -> Result<String, Base58Error> {
    if !data.len().is_multiple_of(8) {
        return Err(Base58Error::InvalidLength);
    }
    let mut out = String::with_capacity((data.len() / 8) * 11);
    for chunk in data.chunks_exact(8) {
        let mut num = u64::from_be_bytes(chunk.try_into().unwrap());
        let mut chars = [ALPHABET[0]; 11];
        for i in (0..11).rev() {
            let rem = (num % 58) as usize;
            num /= 58;
            chars[i] = ALPHABET[rem];
        }
        debug_assert_eq!(num, 0);
        out.push_str(std::str::from_utf8(&chars).unwrap());
    }
    Ok(out)
}

/// Decode a base58 string whose length is a multiple of 11 chars into 8-byte blocks.
/// Rejects any invalid character or 11-char chunk decoding to `> 2^64 - 1`.
pub fn decode_blocks_8(s: &str) -> Result<Vec<u8>, Base58Error> {
    let bytes = s.as_bytes();
    if !bytes.len().is_multiple_of(11) {
        return Err(Base58Error::InvalidLength);
    }
    let mut out = Vec::with_capacity((bytes.len() / 11) * 8);
    for chunk in bytes.chunks_exact(11) {
        let mut acc: u128 = 0;
        for &c in chunk {
            let v = char_to_val(c).ok_or(Base58Error::InvalidCharacter(c))? as u128;
            acc = acc * 58 + v;
        }
        if acc > u64::MAX as u128 {
            return Err(Base58Error::ChunkOverflow);
        }
        out.extend_from_slice(&(acc as u64).to_be_bytes());
    }
    Ok(out)
}
