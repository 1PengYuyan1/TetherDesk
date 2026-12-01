use std::io::{Read, Write};

use argon2::{Algorithm, Argon2, Params, Version};
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use chacha20poly1305::aead::{Aead, KeyInit};
use chacha20poly1305::{ChaCha20Poly1305, Nonce};
use flate2::read::ZlibDecoder;
use flate2::write::ZlibEncoder;
use flate2::Compression;
use rand::RngCore;
use serde::{Deserialize, Serialize};

use crate::error::{Result, TetherError};

pub const TOKEN_PREFIX: &str = "tether://v1:";
/// Default Assist session TTL: 2 hours (prevents forgotten ephemeral assist tokens from lingering).
pub const DEFAULT_ASSIST_TTL_SECS: u64 = 7200;
const ENVELOPE_PLAIN: u8 = 0x00;
const ENVELOPE_PIN_AEAD: u8 = 0x01;
const SALT_LEN: usize = 16;
const NONCE_LEN: usize = 12;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TokenMode {
    Mesh,
    Assist,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TokenPayload {
    pub version: u8,
    pub mode: TokenMode,
    pub network_name: String,
    pub network_secret: String,
    pub subnet: String,
    pub peers: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// Optional initiator SSH public key (OpenSSH format). NEVER a private key or password.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ssh_pubkey: Option<String>,
    /// Assist mode: target's ephemeral virtual IP and forwarded RustDesk port (usually 21118).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assist_target_ip: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assist_target_port: Option<u16>,
    /// Optional Unix epoch timestamp (seconds) when this token was minted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub issued_at: Option<i64>,
    /// Optional Unix epoch timestamp (seconds) after which decoding this token is rejected.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<i64>,
}

impl TokenPayload {
    pub fn remaining_ttl_secs(&self) -> Option<i64> {
        let exp = self.expires_at?;
        Some(exp - chrono::Utc::now().timestamp())
    }

    pub fn validate(&self) -> Result<()> {
        if self.version != 1 {
            return Err(TetherError::Token(format!(
                "unsupported token payload version {}",
                self.version
            )));
        }
        if self.network_name.trim().is_empty() || self.network_secret.trim().is_empty() {
            return Err(TetherError::Token(
                "token missing network_name or network_secret".into(),
            ));
        }
        if self.peers.is_empty() {
            return Err(TetherError::Token(
                "token contains no bootstrap peers".into(),
            ));
        }
        if let Some(exp) = self.expires_at {
            if chrono::Utc::now().timestamp() > exp {
                return Err(TetherError::Token(
                    "token has expired — ask the host to generate a fresh code".into(),
                ));
            }
        }
        if let Some(pk) = &self.ssh_pubkey {
            let trimmed = pk.trim();
            if trimmed.contains("PRIVATE KEY") {
                return Err(TetherError::Token(
                    "refusing token containing private key material".into(),
                ));
            }
            if !(trimmed.starts_with("ssh-ed25519 ")
                || trimmed.starts_with("ssh-rsa ")
                || trimmed.starts_with("ecdsa-sha2-"))
            {
                return Err(TetherError::Token(
                    "ssh_pubkey is not a valid OpenSSH public key".into(),
                ));
            }
        }
        Ok(())
    }
}

/// Encodes a `TokenPayload` into `tether://v1:<base64url>`.
/// If `pin` is `Some`, encrypts compressed JSON with Argon2id + ChaCha20-Poly1305 AEAD.
pub fn encode_token(payload: &TokenPayload, pin: Option<&str>) -> Result<String> {
    payload.validate()?;
    let json_bytes = serde_json::to_vec(payload)?;
    let compressed = zlib_compress(&json_bytes)?;

    let mut envelope = Vec::new();
    match pin {
        None => {
            envelope.push(ENVELOPE_PLAIN);
            envelope.extend_from_slice(&compressed);
        }
        Some(pin_str) => {
            validate_pin(pin_str)?;
            let mut salt = [0u8; SALT_LEN];
            let mut nonce_bytes = [0u8; NONCE_LEN];
            let mut rng = rand::thread_rng();
            rng.fill_bytes(&mut salt);
            rng.fill_bytes(&mut nonce_bytes);

            let key = derive_key_argon2id(pin_str, &salt)?;
            let cipher = ChaCha20Poly1305::new_from_slice(&key)
                .map_err(|_| TetherError::Token("failed to initialize AEAD cipher".into()))?;
            let ciphertext = cipher
                .encrypt(Nonce::from_slice(&nonce_bytes), compressed.as_ref())
                .map_err(|_| TetherError::Token("failed to encrypt token payload".into()))?;

            envelope.push(ENVELOPE_PIN_AEAD);
            envelope.extend_from_slice(&salt);
            envelope.extend_from_slice(&nonce_bytes);
            envelope.extend_from_slice(&ciphertext);
        }
    }

    Ok(format!(
        "{}{}",
        TOKEN_PREFIX,
        URL_SAFE_NO_PAD.encode(envelope)
    ))
}

/// Returns `true` if the token is PIN-encrypted and requires a PIN to decode.
pub fn is_pin_protected(token: &str) -> Result<bool> {
    let raw = decode_envelope(token)?;
    match raw.first().copied() {
        Some(ENVELOPE_PLAIN) => Ok(false),
        Some(ENVELOPE_PIN_AEAD) => Ok(true),
        Some(v) => Err(TetherError::Token(format!(
            "unknown envelope tag 0x{v:02x}"
        ))),
        None => Err(TetherError::Token("empty token envelope".into())),
    }
}

/// Decodes a `tether://v1:...` token, verifying integrity and rejecting unexpected secret fields.
pub fn decode_token(token: &str, pin: Option<&str>) -> Result<TokenPayload> {
    let raw = decode_envelope(token)?;
    let (&tag, rest) = raw
        .split_first()
        .ok_or_else(|| TetherError::Token("empty token".into()))?;

    let compressed = match tag {
        ENVELOPE_PLAIN => rest.to_vec(),
        ENVELOPE_PIN_AEAD => {
            let pin_str = pin.ok_or(TetherError::PinRequired)?;
            if rest.len() < SALT_LEN + NONCE_LEN + 16 {
                return Err(TetherError::Token("truncated encrypted token".into()));
            }
            let salt = &rest[..SALT_LEN];
            let nonce_bytes = &rest[SALT_LEN..SALT_LEN + NONCE_LEN];
            let ciphertext = &rest[SALT_LEN + NONCE_LEN..];

            let key = derive_key_argon2id(pin_str, salt)?;
            let cipher = ChaCha20Poly1305::new_from_slice(&key)
                .map_err(|_| TetherError::Token("failed to initialize AEAD cipher".into()))?;
            cipher
                .decrypt(Nonce::from_slice(nonce_bytes), ciphertext)
                .map_err(|_| TetherError::InvalidPin)?
        }
        _ => {
            return Err(TetherError::Token(format!(
                "unsupported envelope tag 0x{tag:02x}"
            )))
        }
    };

    let json_bytes = zlib_decompress(&compressed)?;
    // Defense-in-depth: reject any payload smuggling plaintext system or RustDesk password keys.
    let val: serde_json::Value = serde_json::from_slice(&json_bytes)?;
    if let Some(obj) = val.as_object() {
        for forbidden in [
            "password",
            "rustdesk_password",
            "system_password",
            "ssh_private_key",
        ] {
            if obj.contains_key(forbidden) {
                return Err(TetherError::Token(format!(
                    "token rejected: forbidden field `{forbidden}` present"
                )));
            }
        }
    }

    let payload: TokenPayload = serde_json::from_value(val)?;
    payload.validate()?;
    Ok(payload)
}

/// Generates a cryptographically random 6-digit numeric PIN.
pub fn generate_pin() -> String {
    let mut rng = rand::thread_rng();
    let n: u32 = rand::Rng::gen_range(&mut rng, 0..1_000_000);
    format!("{n:06}")
}

/// Renders an offline monochrome SVG QR code for a pairing token or command.
pub fn render_qr_svg(content: &str) -> Result<String> {
    let code = qrcode::QrCode::new(content.as_bytes())
        .map_err(|e| TetherError::Token(format!("failed to encode QR code: {e}")))?;
    let svg = code
        .render::<qrcode::render::svg::Color>()
        .min_dimensions(200, 200)
        .quiet_zone(true)
        .dark_color(qrcode::render::svg::Color("#0b0f19"))
        .light_color(qrcode::render::svg::Color("#ffffff"))
        .build();
    Ok(svg)
}

/// Renders a compact Unicode half-block QR code suitable for terminal output.
pub fn render_qr_unicode(content: &str) -> Result<String> {
    let code = qrcode::QrCode::new(content.as_bytes())
        .map_err(|e| TetherError::Token(format!("failed to encode QR code: {e}")))?;
    Ok(code
        .render::<qrcode::render::unicode::Dense1x2>()
        .quiet_zone(true)
        .build())
}

fn validate_pin(pin: &str) -> Result<()> {
    if pin.trim().len() < 4 {
        return Err(TetherError::Token(
            "PIN must be at least 4 characters".into(),
        ));
    }
    Ok(())
}

fn decode_envelope(token: &str) -> Result<Vec<u8>> {
    let trimmed = token.trim();
    let encoded = trimmed
        .strip_prefix(TOKEN_PREFIX)
        .ok_or_else(|| TetherError::Token(format!("token must start with `{TOKEN_PREFIX}`")))?;
    URL_SAFE_NO_PAD
        .decode(encoded)
        .map_err(|e| TetherError::Token(format!("invalid base64url encoding: {e}")))
}

fn derive_key_argon2id(pin: &str, salt: &[u8]) -> Result<[u8; 32]> {
    // 19 MiB memory, 2 iterations, 1 lane — OWASP Argon2id baseline, fast on Apple Silicon & x86_64
    let params = Params::new(19 * 1024, 2, 1, Some(32))
        .map_err(|e| TetherError::Token(format!("argon2 params error: {e}")))?;
    let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let mut key = [0u8; 32];
    argon2
        .hash_password_into(pin.as_bytes(), salt, &mut key)
        .map_err(|e| TetherError::Token(format!("argon2 key derivation error: {e}")))?;
    Ok(key)
}

fn zlib_compress(input: &[u8]) -> Result<Vec<u8>> {
    let mut enc = ZlibEncoder::new(Vec::new(), Compression::best());
    enc.write_all(input)?;
    Ok(enc.finish()?)
}

fn zlib_decompress(input: &[u8]) -> Result<Vec<u8>> {
    let mut dec = ZlibDecoder::new(input);
    let mut out = Vec::new();
    dec.read_to_end(&mut out)
        .map_err(|e| TetherError::Token(format!("decompression failed: {e}")))?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_payload() -> TokenPayload {
        TokenPayload {
            version: 1,
            mode: TokenMode::Mesh,
            network_name: "tether-demo-123456".into(),
            network_secret: "secret-high-entropy-value".into(),
            subnet: "10.127.42.0/24".into(),
            peers: vec![
                "tcp://public.easytier.top:11010".into(),
                "tcp://public2.easytier.top:11010".into(),
            ],
            display_name: Some("studio".into()),
            ssh_pubkey: Some("ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAITestKey user@mac".into()),
            assist_target_ip: None,
            assist_target_port: None,
            issued_at: Some(chrono::Utc::now().timestamp()),
            expires_at: None,
        }
    }

    #[test]
    fn plain_token_roundtrip() {
        let p = sample_payload();
        let tok = encode_token(&p, None).unwrap();
        assert!(tok.starts_with(TOKEN_PREFIX));
        assert!(!is_pin_protected(&tok).unwrap());
        let decoded = decode_token(&tok, None).unwrap();
        assert_eq!(decoded, p);
    }

    #[test]
    fn pin_encrypted_token_roundtrip_and_tamper_detection() {
        let p = sample_payload();
        let pin = "482910";
        let tok = encode_token(&p, Some(pin)).unwrap();
        assert!(is_pin_protected(&tok).unwrap());

        assert!(matches!(
            decode_token(&tok, None),
            Err(TetherError::PinRequired)
        ));
        assert!(matches!(
            decode_token(&tok, Some("000000")),
            Err(TetherError::InvalidPin)
        ));

        let decoded = decode_token(&tok, Some(pin)).unwrap();
        assert_eq!(decoded, p);

        // Tamper one character in ciphertext
        let mut chars: Vec<char> = tok.chars().collect();
        let last = chars.len() - 1;
        chars[last] = if chars[last] == 'A' { 'B' } else { 'A' };
        let tampered: String = chars.into_iter().collect();
        assert!(decode_token(&tampered, Some(pin)).is_err());
    }

    #[test]
    fn rejects_private_key_in_ssh_pubkey() {
        let mut p = sample_payload();
        p.ssh_pubkey = Some("-----BEGIN OPENSSH PRIVATE KEY-----".into());
        assert!(encode_token(&p, None).is_err());
    }

    #[test]
    fn renders_offline_qr_svg_and_unicode() {
        let svg = render_qr_svg("tether://v1:sample-token-payload").unwrap();
        assert!(svg.starts_with("<?xml") || svg.starts_with("<svg"));
        assert!(svg.contains("</svg>"));

        let uni = render_qr_unicode("tether://v1:sample-token-payload").unwrap();
        assert!(!uni.trim().is_empty());
    }

    #[test]
    fn rejects_expired_token_and_accepts_future_ttl() {
        let mut expired = sample_payload();
        expired.expires_at = Some(chrono::Utc::now().timestamp() - 60);
        assert!(encode_token(&expired, None).is_err());

        // Simulate decoding an already-minted expired payload
        let raw_json = serde_json::to_vec(&expired).unwrap();
        let compressed = zlib_compress(&raw_json).unwrap();
        let mut env = vec![ENVELOPE_PLAIN];
        env.extend_from_slice(&compressed);
        let tok = format!("{TOKEN_PREFIX}{}", URL_SAFE_NO_PAD.encode(env));
        let err = decode_token(&tok, None).unwrap_err();
        assert!(err.to_string().contains("expired"));

        let mut valid = sample_payload();
        valid.expires_at = Some(chrono::Utc::now().timestamp() + 3600);
        let tok_ok = encode_token(&valid, None).unwrap();
        let dec = decode_token(&tok_ok, None).unwrap();
        assert!(dec.remaining_ttl_secs().unwrap() > 3500);
    }
}
