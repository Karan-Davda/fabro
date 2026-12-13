use std::{path::PathBuf, time::Duration};

/// Configuration for a single `claude -p` runner.
#[derive(Debug, Clone)]
pub struct RunnerConfig {
    /// Path to the `claude` binary.
    pub binary: PathBuf,

    /// Base directory in which a per-invocation scratch dir is created.
    /// Defaults to the OS temp directory.
    pub work_dir: PathBuf,

    /// Wall-clock limit per invocation. The child process is killed when this
    /// elapses.
    pub timeout: Duration,

    /// Tools Claude is allowed to use. Empty means no restriction.
    /// Passed as `--allowedTools <t1,t2,...>`.
    pub allowed_tools: Vec<String>,

    /// Maximum dollar amount Claude may spend on API calls.
    /// Passed as `--max-budget-usd <n>`.
    pub max_budget_usd: Option<f64>,

    /// Maximum number of agentic turns.
    /// Passed as `--max-turns <n>`.
    pub max_turns: Option<u32>,

    /// When true: run with `--bare`, clear the environment entirely, and
    /// re-add only ANTHROPIC_API_KEY + PATH + HOME.
    ///
    /// When false (default): inherit HOME, USER, PATH, TMPDIR from the
    /// parent process, which lets claude authenticate via the existing
    /// logged-in Claude Code session and keeps hooks and skills working.
    pub bare: bool,

    /// Additional environment variables passed to the subprocess after the
    /// standard allowlist. Primarily used in tests to inject fixture-specific
    /// values without polluting the standard env policy.
    pub extra_env: Vec<(String, String)>,
}

impl RunnerConfig {
    pub fn new(binary: impl Into<PathBuf>) -> Self {
        Self {
            binary: binary.into(),
            work_dir: std::env::temp_dir(),
            timeout: Duration::from_secs(300),
            allowed_tools: Vec::new(),
            max_budget_usd: None,
            max_turns: None,
            bare: false,
            extra_env: Vec::new(),
        }
    }
}
