use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum PersonaError {
    #[error("exactly one head agent required, found {0}")]
    InvalidHeadCount(usize),
    #[error("invalid agent id {0:?}: must match [a-z][a-z0-9_]*")]
    InvalidId(String),
    #[error("failed to parse persona config: {0}")]
    Parse(#[from] serde_yaml_ng::Error),
    #[error("failed to read {path}: {source}")]
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
}
