//! The outer envelope of a save file.
//!
//! ```text
//! u32 LE  length of the encrypted data
//! u32 LE  checksum of the encrypted data
//! ...     data: AES-256, ECB mode, no padding (length is a multiple of 16)
//! ```
//!
//! The checksum is a CRC-32 variant (polynomial 0x04C11DB7, most significant bit first,
//! custom start value, inverted in and out) computed over the encrypted bytes.

use super::SaveError;
use aes::Aes256;
use aes::cipher::{Array, BlockCipherDecrypt, BlockCipherEncrypt, KeyInit};

const KEY: [u8; 32] = [
    0xD7, 0x8C, 0x32, 0x4A, 0x94, 0x42, 0x94, 0x3C, 0x6D, 0x65, 0xCE, 0x98, 0x81, 0x85, 0x4C, 0x41,
    0x68, 0x99, 0x22, 0x0C, 0xC7, 0xA1, 0x46, 0x40, 0x93, 0x9B, 0x96, 0x3C, 0x93, 0x2A, 0x6F, 0xAF,
];
const CRC_START: u32 = 0xEFCB_F201;
const CRC_POLY: u32 = 0x04C1_1DB7;
const HEADER: usize = 8;
const BLOCK: usize = 16;
/// Real saves are about 1.5 MB. Anything over this is refused before any allocation.
pub const MAX_DATA: usize = 64 * 1024 * 1024;

const fn crc_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    let mut i = 0;
    while i < 256 {
        let mut c = (i as u32) << 24;
        let mut bit = 0;
        while bit < 8 {
            c = if c & 0x8000_0000 != 0 {
                (c << 1) ^ CRC_POLY
            } else {
                c << 1
            };
            bit += 1;
        }
        table[i] = c;
        i += 1;
    }
    table
}

static CRC_TABLE: [u32; 256] = crc_table();

pub fn checksum(data: &[u8]) -> u32 {
    let mut crc = !CRC_START;
    for &b in data {
        crc = (crc << 8) ^ CRC_TABLE[usize::from((crc >> 24) as u8 ^ b)];
    }
    !crc
}

fn cipher() -> Aes256 {
    Aes256::new(&Array::from(KEY))
}

/// Checks the envelope of a whole file and returns the decrypted data.
pub fn unseal(file: &[u8]) -> Result<Vec<u8>, SaveError> {
    if file.len() < HEADER {
        return Err(SaveError::BadLength("shorter than the header"));
    }
    let declared = u32::from_le_bytes([file[0], file[1], file[2], file[3]]) as usize;
    let stored = u32::from_le_bytes([file[4], file[5], file[6], file[7]]);
    if declared > MAX_DATA {
        return Err(SaveError::TooLarge(declared));
    }
    if declared != file.len() - HEADER {
        return Err(SaveError::BadLength(
            "header length does not match the file",
        ));
    }
    if !declared.is_multiple_of(BLOCK) {
        return Err(SaveError::BadLength("not a multiple of 16"));
    }
    let data = &file[HEADER..];
    if checksum(data) != stored {
        return Err(SaveError::BadChecksum);
    }
    let cipher = cipher();
    let mut out = data.to_vec();
    for block in out.as_chunks_mut::<BLOCK>().0 {
        cipher.decrypt_block(block.into());
    }
    Ok(out)
}

/// Encrypts data (a multiple of 16 bytes) and adds the header.
pub fn seal(plain: &[u8]) -> Result<Vec<u8>, SaveError> {
    if plain.len() > MAX_DATA {
        return Err(SaveError::TooLarge(plain.len()));
    }
    if !plain.len().is_multiple_of(BLOCK) {
        return Err(SaveError::BadLength("not a multiple of 16"));
    }
    let cipher = cipher();
    let mut data = plain.to_vec();
    for block in data.as_chunks_mut::<BLOCK>().0 {
        cipher.encrypt_block(block.into());
    }
    let mut file = Vec::with_capacity(HEADER + data.len());
    file.extend_from_slice(&(data.len() as u32).to_le_bytes());
    file.extend_from_slice(&checksum(&data).to_le_bytes());
    file.extend_from_slice(&data);
    Ok(file)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(blocks: usize) -> Vec<u8> {
        (0..blocks * BLOCK).map(|i| (i * 7 + 3) as u8).collect()
    }

    #[test]
    fn seal_then_unseal_returns_the_data() {
        for blocks in [0, 1, 5, 300] {
            let plain = sample(blocks);
            let file = seal(&plain).unwrap();
            assert_eq!(file.len(), HEADER + plain.len());
            assert_eq!(unseal(&file).unwrap(), plain);
        }
    }

    #[test]
    fn sealing_is_deterministic_and_ecb() {
        let plain = vec![0u8; 3 * BLOCK];
        let file = seal(&plain).unwrap();
        // ECB: equal blocks give equal ciphertext, and nothing is random.
        assert_eq!(
            &file[HEADER..HEADER + BLOCK],
            &file[HEADER + BLOCK..HEADER + 2 * BLOCK]
        );
        assert_eq!(file, seal(&plain).unwrap());
        assert_ne!(&file[HEADER..HEADER + BLOCK], &plain[..BLOCK]);
    }

    #[test]
    fn checksum_known_values() {
        // Empty input gives the start value back (inverted in and out).
        assert_eq!(checksum(&[]), CRC_START);
        assert_ne!(checksum(b"a"), checksum(b"b"));
    }

    #[test]
    fn header_checks_are_clean_errors() {
        assert!(matches!(unseal(&[]), Err(SaveError::BadLength(_))));
        assert!(matches!(unseal(&[0; 7]), Err(SaveError::BadLength(_))));
        let good = seal(&sample(4)).unwrap();
        // Truncated.
        assert!(matches!(
            unseal(&good[..good.len() - 1]),
            Err(SaveError::BadLength(_))
        ));
        // Extra trailing byte.
        let mut longer = good.clone();
        longer.push(0);
        assert!(matches!(unseal(&longer), Err(SaveError::BadLength(_))));
        // Wrong checksum.
        let mut bad = good.clone();
        bad[4] ^= 1;
        assert_eq!(unseal(&bad), Err(SaveError::BadChecksum));
        // Flipped data bit is caught by the checksum.
        let mut flipped = good.clone();
        flipped[HEADER + 5] ^= 0x10;
        assert_eq!(unseal(&flipped), Err(SaveError::BadChecksum));
        // Length not a multiple of 16 (header and file agree).
        let mut odd = vec![0u8; HEADER + 15];
        odd[0] = 15;
        assert!(matches!(unseal(&odd), Err(SaveError::BadLength(_))));
        // Absurd declared length is refused without allocating.
        let mut huge = vec![0u8; HEADER];
        huge[..4].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(matches!(unseal(&huge), Err(SaveError::TooLarge(_))));
        assert!(matches!(seal(&[0; 17]), Err(SaveError::BadLength(_))));
    }

    #[test]
    fn random_bytes_never_panic() {
        let mut x: u64 = 0x1234_5678_9ABC_DEF1;
        let mut next = || {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x
        };
        for round in 0..2000 {
            let len = (next() % 300) as usize;
            let mut buf: Vec<u8> = (0..len).map(|_| next() as u8).collect();
            // Half of the time make the header look plausible so the deeper checks run.
            if round % 2 == 0 && len >= HEADER {
                let body = ((len - HEADER) / BLOCK * BLOCK) as u32;
                buf.truncate(HEADER + body as usize);
                buf[..4].copy_from_slice(&body.to_le_bytes());
            }
            let _ = unseal(&buf);
        }
    }

    /// Reads a real save COPY (outside the repo) given by `RL_TEST_SAVE`.
    /// Skipped when the variable is not set, so CI never needs a real file.
    #[test]
    fn real_save_copy_checksum_and_roundtrip() {
        let Ok(path) = std::env::var("RL_TEST_SAVE") else {
            return;
        };
        let file = std::fs::read(&path).expect("read test copy");
        let plain = unseal(&file).expect("checksum must match the real file");
        assert_eq!(
            seal(&plain).unwrap(),
            file,
            "re-encrypting must give the same bytes"
        );
    }
}
