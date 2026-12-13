# ADR 0003: Claude runner — design, error model, and measured latency

**Status:** Accepted — 2026-12-13

---

## Context

ADR 0001 committed to driving `claude --print --output-format json` as a subprocess and
noted: *"Pipeline throughput will be measured in session 5 and the decision revisited if
the cost proves prohibitive."* `fabro-orchestrator` was a blank stub. This ADR documents
the implementation decisions made in session 5 and fills in the measured latency figure.

---

## Decisions

### 1. `ClaudeResponse` struct derived from real CLI output

The struct fields were taken verbatim from `/tmp/claude-sample.json`, a real capture of
`claude -p --output-format json`. No field names were guessed. Unknown fields are silently
ignored, which keeps the struct forward-compatible with new CLI versions. The fields that
matter to the pipeline are:

| Field | Type | Purpose |
|---|---|---|
| `result` | `String` | The text output from Claude |
| `is_error` | `bool` | Whether Claude reported an error condition |
| `subtype` | `String` | "success" or error variant name |
| `stop_reason` | `Option<String>` | "end_turn", "max_turns", or absent |
| `session_id` | `String` | Assigned by the CLI per invocation |
| `total_cost_usd` | `f64` | API cost for this run |
| `num_turns` | `u32` | Number of agentic turns used |
| `duration_ms` | `u64` | Total wall time in ms |
| `duration_api_ms` | `u64` | API-only time in ms |
| `usage.input_tokens` | `u64` | Input tokens |
| `usage.output_tokens` | `u64` | Output tokens |
| `usage.cache_creation_input_tokens` | `u64` | Cache-write tokens |
| `usage.cache_read_input_tokens` | `u64` | Cache-read tokens |

Token counts are `u64` to match the upstream JSON types without silent truncation.

### 2. Five-variant error model

The runner distinguishes five failure modes, all matchable by the caller:

| Variant | Trigger |
|---|---|
| `Spawn(io::Error)` | `spawn()` rejected by the OS (binary not found, `EPERM`, etc.) |
| `Timeout(Duration)` | Child did not exit within the configured wall-clock limit |
| `NonZeroExit { code, stderr }` | Child exited with a non-zero status |
| `ParseJson(serde_json::Error)` | Child exited 0 but stdout was not valid JSON |
| `ClaudeError { result }` | JSON parsed but `is_error: true`; `result` is Claude's message |

`Timeout` and `NonZeroExit` are both "subprocess misbehaved" but carry different information
and warrant different recovery strategies: a timeout is retriable; a non-zero exit usually
indicates a configuration or authentication problem. `ParseJson` and `ClaudeError` both
happen after a clean exit but are structurally distinct: one means the CLI emitted garbage,
the other means Claude itself reported a problem in a structured way.

### 3. `tokio::process::Command` over `std::process::Command`

The orchestrator runs on a Tokio runtime and will manage several Claude subprocesses
concurrently (one per active agent). `std::process::Command::wait()` parks the OS thread
for the duration of the child's execution. With a thread-pool size equal to the number of
CPU cores, eight concurrent agents would exhaust the pool and stall the event loop.

`tokio::process::Command::wait_with_output()` is a future: it registers a wakeup on the
child's exit signal and immediately returns the thread to the pool. The runtime wakes the
task when the child is ready. No threads are held while waiting.

### 4. Timeout via `kill_on_drop` — not `kill()` after timeout

The natural approach is:

```rust
// THIS DOES NOT COMPILE
let mut child = cmd.spawn()?;
match tokio::time::timeout(dur, child.wait_with_output()).await {
    Err(_) => { child.kill().await?; ... }  // child was moved into wait_with_output
    ...
}
```

`wait_with_output()` takes ownership of `child`. After the future is passed to `timeout`,
the `child` binding is moved and `kill()` is unreachable. The fix is `.kill_on_drop(true)`
on the `Command` before spawning. When the `Child` handle is dropped — which happens
automatically when the `timeout` future is dropped on expiry — Tokio sends `SIGKILL`.

**Known gap:** `kill_on_drop` kills only the direct child process. If Claude has spawned its
own children (e.g. subagents, shell commands), those become orphans. A future improvement
should spawn Claude into a new Unix process group (`unsafe { libc::setsid() }` in a
`pre_exec` hook) and kill the group on timeout. This requires opting into `unsafe` for
that crate, which needs an explicit `Cargo.toml` override per ADR 0001.

### 5. Minimal environment

The parent process (the Fabro server) holds `DATABASE_URL`, `GITHUB_TOKEN`, AWS credentials,
and other secrets. Passing the full environment to every Claude subprocess would leak all of
them into every agent invocation. The runner calls `env_clear()` and then re-adds a small,
controlled set.

**`bare = false` (default):** inherits `HOME`, `USER`, `PATH`, `TMPDIR`. This is enough for
Claude to authenticate via the existing logged-in Claude Code session and for hooks and skills
to work normally. `ANTHROPIC_API_KEY` is not needed and not passed.

**`bare = true`:** adds `--bare` to the CLI args, which forces auth to `ANTHROPIC_API_KEY`
only (no keychain, no OAuth). The env allowlist in this mode is `PATH`, `HOME`, and
`ANTHROPIC_API_KEY`. Use this for isolated sandboxed invocations where the calling process
has an API key but no Claude Code session.

### 6. Fixed CLI flags

`--no-session-persistence` is always set. Without it, every invocation writes a session
record to `~/.claude/`. Thousands of agent invocations would fill the user's home directory,
and the pipeline has no use for resuming these sessions.

`--permission-prompts none` is always set. A headless subprocess cannot answer a permission
dialog. Auto-denying anything that would prompt prevents the process from hanging and
triggering the timeout.

### 7. Tool restriction and turn limit

`--allowedTools` restricts which Claude tools are available. The `RunnerConfig.allowed_tools`
field is passed as a comma-separated list when non-empty.

`--max-turns` is confirmed to be accepted by the installed `claude` binary (tested in
session 5: `claude -p "hi" --max-turns 1 --output-format json` returned a valid response).
It is passed when `RunnerConfig.max_turns` is set.

`--max-budget-usd` provides a cost ceiling per invocation. Passed when
`RunnerConfig.max_budget_usd` is set.

### 8. Per-invocation scratch directory

`tempfile::TempDir::new_in(&config.work_dir)` creates a fresh empty directory for each
`run()` call. Claude's current working directory is set to this scratch dir. This prevents
Claude from passively reading any project files. The `TempDir` is owned by the `run()` stack
frame and is deleted when the frame exits, even on error.

---

## Measured latency

Integration test: `FABRO_LIVE=1 cargo test -p fabro-orchestrator -- --ignored --nocapture`

Prompt: `"Say OK"` · Model: claude-sonnet-4-6 · Measured in session 5 on 2026-12-13.

| Run | Wall time |
|---|---|
| 1 | 5.00 s |
| 2 | 4.52 s |
| 3 | 4.27 s |
| 4 | 4.40 s |
| 5 | 4.50 s |

**Median: 4.50 s**

This is the wall time for a minimal "Say OK" prompt with no tool use, measured from
`spawn()` to `wait_with_output()` returning, including process startup. It includes
the full Claude Code startup sequence (session init, system prompt render, one API
round-trip). For a content pipeline where each invocation does seconds to minutes
of meaningful work, 4.5 s startup is acceptable.

The decision in ADR 0001 stands. If the pipeline moves to sub-second agent
invocations in a future phase, revisit whether a persistent background session
(`--bg`) or the stream-json input format would reduce per-call overhead.

---

## Consequences

- All agent invocations go through `ClaudeRunner::run()`. The runner is the single point
  where the subprocess lifecycle, environment policy, and error taxonomy are enforced.
- `bare = false` is the production default. Callers that need API-key-only auth (e.g.
  sandboxed Lens invocations) set `bare = true`.
- The orphan-process gap is documented here and in a code comment. It is acceptable for
  now because Claude's child processes are short-lived and the OS reaps them when the
  parent (the `claude` binary) exits. The process-group fix requires an `unsafe` opt-in
  and will be addressed in a dedicated session.
- `tempfile` is a new Cargo dependency. It is a pure Rust library with no system-tool
  component and therefore does not require `devbox add`.
