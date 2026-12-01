pub mod config;
pub mod doctor;
pub mod easytier;
pub mod error;
pub mod ide;
pub mod pack;
pub mod peers;
pub mod platform;
pub mod rustdesk;
pub mod ssh;
pub mod token;

pub use error::{Result, TetherError};

/// Verifies that `bytes` match an expected lowercase/uppercase hex SHA-256 digest
/// (optionally prefixed with `sha256:`).
pub fn verify_sha256_hex(bytes: &[u8], expected: &str) -> Result<()> {
    use sha2::{Digest, Sha256};
    let clean_expected = expected
        .trim()
        .strip_prefix("sha256:")
        .unwrap_or(expected.trim())
        .to_ascii_lowercase();
    if clean_expected.len() != 64 || !clean_expected.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(TetherError::Config(format!(
            "invalid SHA-256 digest format: `{expected}`"
        )));
    }
    let actual = hex::encode(Sha256::digest(bytes));
    if actual != clean_expected {
        return Err(TetherError::Config(format!(
            "SHA-256 integrity verification failed (expected {clean_expected}, got {actual})"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verifies_sha256_hex_digest_strictly() {
        let data = b"tetherdesk-release-binary";
        let expected = "sha256:4a2f431823e211b6d544f082dc8b8d56efba183be1f72b39f4c493b7cb695467";
        use sha2::{Digest, Sha256};
        let real = hex::encode(Sha256::digest(data));
        assert!(verify_sha256_hex(data, &format!("sha256:{real}")).is_ok());
        assert!(verify_sha256_hex(data, &real.to_uppercase()).is_ok());
        assert!(verify_sha256_hex(data, expected).is_err());
        assert!(verify_sha256_hex(data, "not-a-hash").is_err());
    }
}
