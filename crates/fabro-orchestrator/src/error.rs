use std::time::Duration;

#[derive(Debug, thiserror::Error)]
pub enum RunnerError {
    /// The OS rejected the `spawn()` call (binary not found, permission denied, etc.).
    #[error("failed to spawn claude: {0}")]
    Spawn(#[source] std::io::Error),

    /// The child process did not exit within the configured timeout.
    /// The process was killed via `kill_on_drop`.
    #[error("claude timed out after {0:?}")]
    Timeout(Duration),

    /// The child exited with a non-zero status.
    #[error("claude exited with code {code}: {stderr}")]
    NonZeroExit { code: i32, stderr: String },

    /// The child exited 0 but stdout was not valid JSON.
    #[error("failed to parse claude output: {0}")]
    ParseJson(#[from] serde_json::Error),

    /// JSON parsed successfully but `is_error: true` — Claude reported an error.
    #[error("claude reported an error: {result}")]
    ClaudeError { result: String },
}
