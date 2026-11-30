use std::path::PathBuf;
use thiserror::Error;

pub type Result<T> = std::result::Result<T, TetherError>;

#[derive(Debug, Error)]
pub enum TetherError {
    #[error("isolation safety violation: {0}")]
    IsolationViolation(String),

    #[error("configuration error: {0}")]
    Config(String),

    #[error("invalid token: {0}")]
    Token(String),

    #[error("token requires a PIN to decrypt")]
    PinRequired,

    #[error("invalid PIN or corrupted encrypted token")]
    InvalidPin,

    #[error("peer discovery/probing error: {0}")]
    Peer(String),

    #[error("easytier error: {0}")]
    EasyTier(String),

    #[error("rustdesk error: {0}")]
    RustDesk(String),

    #[error("ssh config/key error: {0}")]
    Ssh(String),

    #[error("platform error: {0}")]
    Platform(String),

    #[error("external command `{cmd}` failed: {detail}")]
    CommandFailed { cmd: String, detail: String },

    #[error("file `{path}` error: {source}")]
    FileIo {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error(transparent)]
    Io(#[from] std::io::Error),

    #[error(transparent)]
    Http(#[from] reqwest::Error),

    #[error(transparent)]
    Json(#[from] serde_json::Error),

    #[error(transparent)]
    TomlDe(#[from] toml::de::Error),

    #[error(transparent)]
    TomlSer(#[from] toml::ser::Error),
}

impl TetherError {
    pub fn file_io(path: impl Into<PathBuf>, source: std::io::Error) -> Self {
        Self::FileIo {
            path: path.into(),
            source,
        }
    }
}
