use std::path::PathBuf;
use std::process::{Command, Stdio};

use serde::{Deserialize, Serialize};

use crate::error::{Result, TetherError};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum IdeKind {
    VsCode,
    Cursor,
    Antigravity,
}

impl IdeKind {
    pub fn parse_str(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "vscode" | "code" | "vs-code" => Some(Self::VsCode),
            "cursor" => Some(Self::Cursor),
            "antigravity" | "agy" => Some(Self::Antigravity),
            _ => None,
        }
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            Self::VsCode => "VS Code",
            Self::Cursor => "Cursor",
            Self::Antigravity => "Antigravity",
        }
    }

    pub fn uri_scheme(&self) -> &'static str {
        match self {
            Self::VsCode => "vscode",
            Self::Cursor => "cursor",
            Self::Antigravity => "antigravity",
        }
    }

    fn cli_candidates(&self) -> &'static [&'static str] {
        match self {
            Self::VsCode => &["code"],
            Self::Cursor => &["cursor"],
            Self::Antigravity => &["antigravity", "agy"],
        }
    }

    #[cfg(target_os = "macos")]
    fn macos_app_names(&self) -> &'static [&'static str] {
        match self {
            Self::VsCode => &["Visual Studio Code.app"],
            Self::Cursor => &["Cursor.app"],
            Self::Antigravity => &["Antigravity.app"],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectedIde {
    pub kind: IdeKind,
    pub name: String,
    pub available: bool,
    pub cli_path: Option<String>,
}

/// Detects locally installed IDEs supporting Remote-SSH (VS Code, Cursor, Antigravity).
pub fn detect_installed_ides() -> Vec<DetectedIde> {
    [IdeKind::Antigravity, IdeKind::Cursor, IdeKind::VsCode]
        .into_iter()
        .map(|kind| {
            let cli = find_ide_cli(kind);
            let app_exists = has_macos_app(kind);
            DetectedIde {
                kind,
                name: kind.display_name().to_string(),
                available: cli.is_some() || app_exists,
                cli_path: cli.map(|p| p.to_string_lossy().to_string()),
            }
        })
        .collect()
}

/// Validates an SSH alias/target identifier to prevent argument or shell injection.
pub fn is_safe_ssh_alias(alias: &str) -> bool {
    !alias.is_empty()
        && alias.len() <= 128
        && !alias.starts_with('-')
        && alias
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | ':' | '@'))
}

/// Builds a standard `vscode-remote` Remote-SSH URI for VS Code / Cursor / Antigravity.
pub fn build_remote_ssh_uri(
    kind: IdeKind,
    ssh_alias: &str,
    remote_dir: Option<&str>,
) -> Result<String> {
    let alias = ssh_alias.trim();
    if !is_safe_ssh_alias(alias) {
        return Err(TetherError::Config(format!(
            "invalid SSH alias for IDE launch: `{alias}`"
        )));
    }
    let dir = remote_dir
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("/");
    let normalized_dir = if dir.starts_with('/') {
        dir.to_string()
    } else {
        format!("/{dir}")
    };
    Ok(format!(
        "{}://vscode-remote/ssh-remote+{}{}",
        kind.uri_scheme(),
        alias,
        normalized_dir
    ))
}

/// Launches VS Code / Cursor / Antigravity connected directly via Remote-SSH to `ssh_alias`.
pub fn launch_ide_remote_ssh(
    kind: IdeKind,
    ssh_alias: &str,
    remote_dir: Option<&str>,
) -> Result<String> {
    let alias = ssh_alias.trim();
    if !is_safe_ssh_alias(alias) {
        return Err(TetherError::Config(format!(
            "invalid SSH alias for IDE launch: `{alias}`"
        )));
    }
    let clean_dir = remote_dir.map(str::trim).filter(|s| !s.is_empty());

    // Prefer native CLI `--remote ssh-remote+<alias> [dir]` if installed in PATH.
    if let Some(cli_bin) = find_ide_cli(kind) {
        let mut cmd = Command::new(&cli_bin);
        cmd.arg("--remote").arg(format!("ssh-remote+{alias}"));
        if let Some(dir) = clean_dir {
            cmd.arg(dir);
        }
        cmd.stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            cmd.process_group(0);
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000);
        }
        cmd.spawn().map_err(|e| {
            TetherError::Platform(format!(
                "failed to launch {} CLI (`{}`): {e}",
                kind.display_name(),
                cli_bin.display()
            ))
        })?;
        return Ok(format!(
            "Opened {} Remote-SSH to {alias}",
            kind.display_name()
        ));
    }

    // Fallback: invoke the OS URI handler (`vscode://`, `cursor://`, `antigravity://`).
    let uri = build_remote_ssh_uri(kind, alias, clean_dir)?;
    open_uri(&uri)?;
    Ok(format!(
        "Opened {} Remote-SSH URI ({alias})",
        kind.display_name()
    ))
}

fn open_uri(uri: &str) -> Result<()> {
    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg(uri)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| TetherError::Platform(format!("failed to open `{uri}`: {e}")))?;
        Ok(())
    }
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::process::CommandExt;
        Command::new("xdg-open")
            .arg(uri)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .process_group(0)
            .spawn()
            .map_err(|e| TetherError::Platform(format!("failed to open `{uri}`: {e}")))?;
        Ok(())
    }
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        Command::new("cmd")
            .args(["/C", "start", "", uri])
            .creation_flags(0x0800_0000)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| TetherError::Platform(format!("failed to open `{uri}`: {e}")))?;
        Ok(())
    }
}

fn find_ide_cli(kind: IdeKind) -> Option<PathBuf> {
    let mut names: Vec<String> = Vec::new();
    for base in kind.cli_candidates() {
        names.push((*base).to_string());
        #[cfg(windows)]
        {
            names.push(format!("{base}.cmd"));
            names.push(format!("{base}.exe"));
        }
    }

    if let Some(path_var) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path_var) {
            for name in &names {
                let p = dir.join(name);
                if p.is_file() {
                    return Some(p);
                }
            }
        }
    }

    #[cfg(target_os = "macos")]
    {
        for app in kind.macos_app_names() {
            for base in kind.cli_candidates() {
                let candidate = PathBuf::from("/Applications")
                    .join(app)
                    .join("Contents/Resources/app/bin")
                    .join(base);
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
    }

    None
}

fn has_macos_app(kind: IdeKind) -> bool {
    #[cfg(target_os = "macos")]
    {
        for app in kind.macos_app_names() {
            if PathBuf::from("/Applications").join(app).exists() {
                return true;
            }
            if let Some(home) = dirs::home_dir() {
                if home.join("Applications").join(app).exists() {
                    return true;
                }
            }
        }
    }
    let _ = kind;
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_valid_remote_ssh_uris_and_rejects_injection() {
        assert_eq!(
            build_remote_ssh_uri(IdeKind::VsCode, "tether-gpu", Some("/home/ubuntu/app")).unwrap(),
            "vscode://vscode-remote/ssh-remote+tether-gpu/home/ubuntu/app"
        );
        assert_eq!(
            build_remote_ssh_uri(IdeKind::Cursor, "tether-gpu", None).unwrap(),
            "cursor://vscode-remote/ssh-remote+tether-gpu/"
        );
        assert_eq!(
            build_remote_ssh_uri(IdeKind::Antigravity, "tether-gpu", Some("work/repo")).unwrap(),
            "antigravity://vscode-remote/ssh-remote+tether-gpu/work/repo"
        );
        assert!(build_remote_ssh_uri(IdeKind::VsCode, "host; rm -rf /", None).is_err());
        assert!(build_remote_ssh_uri(IdeKind::VsCode, "-oProxyCommand=bad", None).is_err());
    }
}
