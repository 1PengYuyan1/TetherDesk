use std::fs;
use std::path::{Path, PathBuf};

use base64::engine::general_purpose::STANDARD_NO_PAD;
use base64::Engine;
use sha2::{Digest, Sha256};

use crate::config::atomic_write_private;
use crate::error::{Result, TetherError};

pub const BEGIN_MARKER: &str = "# BEGIN TETHERDESK MANAGED";
pub const END_MARKER: &str = "# END TETHERDESK MANAGED";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SshHostEntry {
    /// Alias written to `~/.ssh/config`, e.g. `tether-ubuntu-pc`.
    pub alias: String,
    pub hostname_ip: String,
    pub user: Option<String>,
    pub port: Option<u16>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicKeyInfo {
    pub key_type: String,
    pub fingerprint_sha256: String,
    pub comment: Option<String>,
    pub raw_line: String,
}

pub fn default_ssh_dir() -> Result<PathBuf> {
    let home = dirs::home_dir()
        .ok_or_else(|| TetherError::Ssh("cannot determine user home directory".into()))?;
    Ok(home.join(".ssh"))
}

pub fn default_ssh_config_path() -> Result<PathBuf> {
    Ok(default_ssh_dir()?.join("config"))
}

pub fn default_authorized_keys_path() -> Result<PathBuf> {
    Ok(default_ssh_dir()?.join("authorized_keys"))
}

/// Discovers the user's local Ed25519 (preferred) or RSA public key if present.
pub fn read_local_public_key() -> Result<Option<PublicKeyInfo>> {
    let ssh_dir = default_ssh_dir()?;
    for name in ["id_ed25519.pub", "id_ecdsa.pub", "id_rsa.pub"] {
        let path = ssh_dir.join(name);
        if path.exists() {
            let content = fs::read_to_string(&path).map_err(|e| TetherError::file_io(&path, e))?;
            if let Some(line) = content.lines().find(|l| !l.trim().is_empty()) {
                return Ok(Some(parse_public_key(line)?));
            }
        }
    }
    Ok(None)
}

/// Parses an OpenSSH public key line and computes its standard `SHA256:...` fingerprint.
pub fn parse_public_key(line: &str) -> Result<PublicKeyInfo> {
    let trimmed = line.trim();
    let mut parts = trimmed.split_whitespace();
    let key_type = parts
        .next()
        .ok_or_else(|| TetherError::Ssh("empty SSH public key".into()))?;
    let key_b64 = parts
        .next()
        .ok_or_else(|| TetherError::Ssh("SSH public key missing base64 data".into()))?;
    let comment = parts.collect::<Vec<_>>().join(" ");

    let decoded = base64::engine::general_purpose::STANDARD
        .decode(key_b64)
        .map_err(|e| TetherError::Ssh(format!("invalid SSH public key base64: {e}")))?;
    let digest = Sha256::digest(&decoded);
    let fp = format!("SHA256:{}", STANDARD_NO_PAD.encode(digest));

    Ok(PublicKeyInfo {
        key_type: key_type.to_string(),
        fingerprint_sha256: fp,
        comment: if comment.is_empty() {
            None
        } else {
            Some(comment)
        },
        raw_line: trimmed.to_string(),
    })
}

/// Appends an OpenSSH public key to `authorized_keys` idempotently (deduplicated by key blob).
/// Caller MUST display `PublicKeyInfo::fingerprint_sha256` and obtain explicit user confirmation first.
pub fn install_authorized_key(path: &Path, key: &PublicKeyInfo) -> Result<bool> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| TetherError::file_io(parent, e))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(parent, fs::Permissions::from_mode(0o700));
        }
    }

    let existing = if path.exists() {
        fs::read_to_string(path).map_err(|e| TetherError::file_io(path, e))?
    } else {
        String::new()
    };

    let target_blob = key.raw_line.split_whitespace().nth(1).unwrap_or("");
    for line in existing.lines() {
        let blob = line.split_whitespace().nth(1).unwrap_or("");
        if !target_blob.is_empty() && blob == target_blob {
            return Ok(false); // already present
        }
    }

    let mut updated = existing;
    if !updated.is_empty() && !updated.ends_with('\n') {
        updated.push('\n');
    }
    updated.push_str(&key.raw_line);
    updated.push('\n');

    atomic_write_private(path, updated.as_bytes())?;
    Ok(true)
}

/// Losslessly replaces only the `# BEGIN TETHERDESK MANAGED` .. `# END TETHERDESK MANAGED`
/// block inside `ssh_config_path`, preserving all user-defined hosts byte-for-byte.
pub fn sync_ssh_config(ssh_config_path: &Path, entries: &[SshHostEntry]) -> Result<bool> {
    let existing = if ssh_config_path.exists() {
        fs::read_to_string(ssh_config_path).map_err(|e| TetherError::file_io(ssh_config_path, e))?
    } else {
        String::new()
    };

    let updated = render_updated_ssh_config(&existing, entries);
    if updated == existing {
        return Ok(false);
    }

    atomic_write_private(ssh_config_path, updated.as_bytes())?;
    Ok(true)
}

pub fn render_updated_ssh_config(existing: &str, entries: &[SshHostEntry]) -> String {
    let managed_block = render_managed_block(entries);

    if let (Some(begin_idx), Some(end_idx)) =
        (existing.find(BEGIN_MARKER), existing.find(END_MARKER))
    {
        if begin_idx <= end_idx {
            let after_end = end_idx + END_MARKER.len();
            let rest = existing[after_end..].trim_start_matches('\n');
            let prefix = existing[..begin_idx].trim_end_matches('\n');

            let mut out = String::new();
            if !prefix.is_empty() {
                out.push_str(prefix);
                out.push_str("\n\n");
            }
            if !managed_block.is_empty() {
                out.push_str(&managed_block);
                out.push('\n');
            }
            if !rest.is_empty() {
                if !out.is_empty() && !out.ends_with("\n\n") {
                    out.push('\n');
                }
                out.push_str(rest);
                if !out.ends_with('\n') {
                    out.push('\n');
                }
            }
            return out;
        }
    }

    // No existing managed block yet.
    if managed_block.is_empty() {
        return existing.to_string();
    }

    let mut out = existing.to_string();
    if !out.is_empty() {
        if !out.ends_with('\n') {
            out.push('\n');
        }
        if !out.ends_with("\n\n") {
            out.push('\n');
        }
    }
    out.push_str(&managed_block);
    out.push('\n');
    out
}

fn render_managed_block(entries: &[SshHostEntry]) -> String {
    if entries.is_empty() {
        return String::new();
    }
    let mut s = String::new();
    s.push_str(BEGIN_MARKER);
    s.push('\n');
    s.push_str("# Managed automatically by TetherDesk (`tether list`). Do not edit manually.\n");
    for e in entries {
        s.push_str(&format!("Host {}\n", e.alias));
        s.push_str(&format!("    HostName {}\n", e.hostname_ip));
        if let Some(u) = &e.user {
            s.push_str(&format!("    User {}\n", u));
        }
        if let Some(p) = e.port {
            s.push_str(&format!("    Port {}\n", p));
        }
        s.push_str("    StrictHostKeyChecking accept-new\n");
        s.push_str("    ServerAliveInterval 30\n");
    }
    s.push_str(END_MARKER);
    s
}

/// Builds a safe TetherDesk SSH alias (`tether-<hostname>`) that won't shadow user hosts.
pub fn alias_for_host(hostname: &str) -> String {
    let clean = crate::config::sanitize_hostname(hostname).to_lowercase();
    if clean.starts_with("tether-") {
        clean
    } else {
        format!("tether-{clean}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn ssh_config_sync_is_lossless_and_idempotent() {
        let dir = TempDir::new().unwrap();
        let cfg_path = dir.path().join("config");
        let original = "Host ubuntu-pc\n    HostName 10.126.126.1\n    User ubuntu\n";
        fs::write(&cfg_path, original).unwrap();

        let entries = vec![SshHostEntry {
            alias: "tether-ubuntu-pc".into(),
            hostname_ip: "10.127.42.2".into(),
            user: None,
            port: None,
        }];

        assert!(sync_ssh_config(&cfg_path, &entries).unwrap());
        let first = fs::read_to_string(&cfg_path).unwrap();
        assert!(first.contains("Host ubuntu-pc\n    HostName 10.126.126.1\n    User ubuntu"));
        assert!(first.contains(BEGIN_MARKER));
        assert!(first.contains("Host tether-ubuntu-pc"));
        assert!(first.contains("HostName 10.127.42.2"));
        assert!(first.contains(END_MARKER));

        // Second sync with same entries is a no-op
        assert!(!sync_ssh_config(&cfg_path, &entries).unwrap());

        // Updating entries replaces only managed block
        let updated_entries = vec![SshHostEntry {
            alias: "tether-workstation".into(),
            hostname_ip: "10.127.42.9".into(),
            user: Some("dev".into()),
            port: Some(2222),
        }];
        assert!(sync_ssh_config(&cfg_path, &updated_entries).unwrap());
        let second = fs::read_to_string(&cfg_path).unwrap();
        assert!(second.contains("Host ubuntu-pc\n    HostName 10.126.126.1\n    User ubuntu"));
        assert!(!second.contains("tether-ubuntu-pc"));
        assert!(second.contains("Host tether-workstation"));
        assert!(second.contains("Port 2222"));
    }

    #[test]
    fn authorized_keys_dedup_and_fingerprint() {
        let dir = TempDir::new().unwrap();
        let ak = dir.path().join("authorized_keys");
        let pub_line = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOMqqnkVzrm0SdG6UOoqKLsabgH5C9okWi0dh2l9GKJl test@mac";
        let info = parse_public_key(pub_line).unwrap();
        assert!(info.fingerprint_sha256.starts_with("SHA256:"));
        assert_eq!(info.comment.as_deref(), Some("test@mac"));

        assert!(install_authorized_key(&ak, &info).unwrap());
        assert!(!install_authorized_key(&ak, &info).unwrap());
        let content = fs::read_to_string(&ak).unwrap();
        assert_eq!(content.lines().count(), 1);
    }
}
