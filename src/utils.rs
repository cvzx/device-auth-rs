use rand::{rngs::OsRng, TryRngCore};
use sha2::{Digest, Sha256};

pub fn secure_random_hex(byte_length: usize) -> String {
    let mut bytes = vec![0u8; byte_length];
    OsRng.try_fill_bytes(&mut bytes).unwrap();

    hex::encode(bytes)
}

pub fn sha256_random_hex(byte_length: usize) -> String {
    let mut bytes = vec![0u8; byte_length];
    OsRng.try_fill_bytes(&mut bytes).unwrap();

    hex::encode(Sha256::digest(&bytes))
}
