use serde::Deserialize;

/// The structured result emitted by `claude -p --output-format json`.
/// Fields are derived from the real CLI output; unknown fields are ignored
/// for forward compatibility with new Claude CLI versions.
#[derive(Debug, Deserialize)]
pub struct ClaudeResponse {
    /// The text output Claude produced.
    pub result: String,

    /// Whether Claude reported an error condition (`is_error: true`).
    pub is_error: bool,

    /// "success" on a normal run; some other string on error paths.
    pub subtype: String,

    /// Why the run stopped: "end_turn", "max_turns", or absent.
    #[serde(default)]
    pub stop_reason: Option<String>,

    /// Session identifier assigned by the CLI.
    #[serde(default)]
    pub session_id: String,

    /// Total API cost in USD.
    #[serde(default)]
    pub total_cost_usd: f64,

    /// Number of agentic turns used.
    #[serde(default)]
    pub num_turns: u32,

    /// Total wall time including process startup, in milliseconds.
    #[serde(default)]
    pub duration_ms: u64,

    /// Time spent waiting for the Anthropic API, in milliseconds.
    #[serde(default)]
    pub duration_api_ms: u64,

    /// Token usage for this invocation.
    #[serde(default)]
    pub usage: Usage,
}

/// Token counts from a single `claude -p` invocation.
#[derive(Debug, Default, Deserialize)]
pub struct Usage {
    #[serde(default)]
    pub input_tokens: u64,
    #[serde(default)]
    pub output_tokens: u64,
    #[serde(default)]
    pub cache_creation_input_tokens: u64,
    #[serde(default)]
    pub cache_read_input_tokens: u64,
}
