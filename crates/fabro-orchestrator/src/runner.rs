use std::process::Stdio;

use tokio::process::Command;

use crate::{config::RunnerConfig, error::RunnerError, response::ClaudeResponse};

pub struct ClaudeRunner {
    config: RunnerConfig,
}

impl ClaudeRunner {
    pub fn new(config: RunnerConfig) -> Self {
        Self { config }
    }

    pub async fn run(&self, prompt: &str) -> Result<ClaudeResponse, RunnerError> {
        let scratch = tempfile::Builder::new()
            .prefix("fabro-runner-")
            .tempdir_in(&self.config.work_dir)
            .map_err(RunnerError::Spawn)?;

        let mut cmd = Command::new(&self.config.binary);

        // Core non-interactive flags.
        cmd.args(["-p", "--output-format", "json", "--no-session-persistence"]);

        if self.config.bare {
            cmd.arg("--bare");
        }

        // Always deny permission prompts: headless subprocess cannot answer dialogs.
        cmd.args(["--permission-prompts", "none"]);

        if !self.config.allowed_tools.is_empty() {
            cmd.arg("--allowedTools");
            cmd.arg(self.config.allowed_tools.join(","));
        }

        if let Some(budget) = self.config.max_budget_usd {
            cmd.args(["--max-budget-usd", &budget.to_string()]);
        }

        if let Some(turns) = self.config.max_turns {
            cmd.args(["--max-turns", &turns.to_string()]);
        }

        cmd.arg(prompt);

        // Scratch directory: Claude gets an empty sandbox.
        cmd.current_dir(scratch.path());

        // Environment: minimal set, controlled by the `bare` flag.
        //
        // bare = true: clear everything; re-add only what `--bare` needs for
        // auth (ANTHROPIC_API_KEY) plus PATH and HOME for binary resolution
        // and TLS root-cert lookup.
        //
        // bare = false (default): inherit the four variables that let Claude
        // authenticate via the existing logged-in session and behave normally.
        // The parent's DATABASE_URL, GITHUB_TOKEN, AWS_* etc. are NOT passed.
        cmd.env_clear();
        let inherit = if self.config.bare {
            &["PATH", "HOME"][..]
        } else {
            &["HOME", "USER", "PATH", "TMPDIR"][..]
        };
        for key in inherit {
            if let Ok(val) = std::env::var(key) {
                cmd.env(key, val);
            }
        }
        if self.config.bare
            && let Ok(key) = std::env::var("ANTHROPIC_API_KEY")
        {
            cmd.env("ANTHROPIC_API_KEY", key);
        }
        for (k, v) in &self.config.extra_env {
            cmd.env(k, v);
        }

        cmd.stdout(Stdio::piped()).stderr(Stdio::piped());

        // kill_on_drop(true): if the timeout future is dropped before the child
        // exits, tokio sends SIGKILL automatically. This avoids the
        // use-after-move issue that would arise from calling child.kill() after
        // wait_with_output() has consumed the child handle.
        //
        // Known gap: this kills only the direct child process. If Claude has
        // spawned its own children, those become orphans. A follow-up should
        // spawn into a new process group and kill the group on timeout.
        cmd.kill_on_drop(true);

        let child = cmd.spawn().map_err(RunnerError::Spawn)?;

        let output = tokio::time::timeout(self.config.timeout, child.wait_with_output())
            .await
            .map_err(|_| RunnerError::Timeout(self.config.timeout))?
            .map_err(RunnerError::Spawn)?;

        if !output.status.success() {
            let code = output.status.code().unwrap_or(-1);
            let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
            return Err(RunnerError::NonZeroExit { code, stderr });
        }

        let response: ClaudeResponse = serde_json::from_slice(&output.stdout)?;

        if response.is_error {
            return Err(RunnerError::ClaudeError {
                result: response.result,
            });
        }

        Ok(response)
    }
}
