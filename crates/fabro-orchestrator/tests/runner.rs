use std::{path::PathBuf, time::Duration};

use fabro_orchestrator::{ClaudeRunner, RunnerConfig, RunnerError};

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

fn config(script: &str) -> RunnerConfig {
    RunnerConfig {
        binary: fixture(script),
        work_dir: std::env::temp_dir(),
        timeout: Duration::from_secs(5),
        allowed_tools: vec![],
        max_budget_usd: None,
        max_turns: None,
        bare: false,
        extra_env: vec![],
    }
}

#[tokio::test]
async fn success_returns_response() {
    let runner = ClaudeRunner::new(config("claude_success.sh"));
    let resp = runner.run("test").await.expect("should succeed");
    assert_eq!(resp.result, "Hello from fixture");
    assert!(!resp.is_error);
    assert_eq!(resp.subtype, "success");
    assert_eq!(resp.num_turns, 1);
}

#[tokio::test]
async fn nonzero_exit_returns_error() {
    let runner = ClaudeRunner::new(config("claude_nonzero.sh"));
    let err = runner.run("test").await.unwrap_err();
    match err {
        RunnerError::NonZeroExit { code, stderr } => {
            assert_eq!(code, 1);
            assert!(stderr.contains("something went wrong"), "stderr: {stderr}");
        }
        other => panic!("expected NonZeroExit, got {other}"),
    }
}

/// Verifies that kill_on_drop actually terminates the child.
///
/// The fixture writes its PID to a file before sleeping. After the runner
/// returns Timeout, we poll `kill -0 <pid>` (read-only signal, no unsafe)
/// until the process disappears or a 1-second deadline expires.
#[tokio::test]
async fn timeout_kills_hanging_process() {
    let pid_file = std::env::temp_dir().join(format!(
        "fabro-test-pid-{}.txt",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .subsec_nanos()
    ));

    let runner = ClaudeRunner::new(RunnerConfig {
        timeout: Duration::from_millis(500),
        extra_env: vec![("FABRO_PID_FILE".into(), pid_file.display().to_string())],
        ..config("claude_hang.sh")
    });

    let start = std::time::Instant::now();
    let err = runner.run("test").await.unwrap_err();

    assert!(
        start.elapsed() < Duration::from_secs(5),
        "timeout took too long: {:?}",
        start.elapsed()
    );
    assert!(
        matches!(err, RunnerError::Timeout(_)),
        "expected Timeout, got {err}"
    );

    // Read the PID the script left behind.
    let pid_str = std::fs::read_to_string(&pid_file)
        .expect("PID file should exist — script wrote it before sleeping")
        .trim()
        .to_owned();
    let _ = std::fs::remove_file(&pid_file);

    // Poll kill -0 until the process is gone or we give up after 1 s.
    // kill -0 sends no signal; it succeeds iff the process exists and is
    // reachable. A non-zero exit means the process is gone.
    let deadline = std::time::Instant::now() + Duration::from_secs(1);
    loop {
        let alive = std::process::Command::new("kill")
            .args(["-0", &pid_str])
            .status()
            .expect("kill command should run")
            .success();

        if !alive {
            break; // process is gone — kill_on_drop worked
        }
        assert!(
            std::time::Instant::now() < deadline,
            "process {pid_str} still alive 1 s after Timeout — kill_on_drop did not fire"
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

#[tokio::test]
async fn garbage_stdout_returns_parse_error() {
    let runner = ClaudeRunner::new(config("claude_garbage.sh"));
    let err = runner.run("test").await.unwrap_err();
    assert!(
        matches!(err, RunnerError::ParseJson(_)),
        "expected ParseJson, got {err}"
    );
}

#[tokio::test]
async fn is_error_flag_returns_claude_error() {
    let runner = ClaudeRunner::new(config("claude_error_flag.sh"));
    let err = runner.run("test").await.unwrap_err();
    match err {
        RunnerError::ClaudeError { result } => {
            assert_eq!(result, "fixture error message");
        }
        other => panic!("expected ClaudeError, got {other}"),
    }
}

/// Calls the real `claude` binary five times and prints the median wall time.
/// Requires a live Claude Code session. Run with:
///
///   FABRO_LIVE=1 cargo test -p fabro-orchestrator -- --ignored --nocapture
#[tokio::test]
#[ignore]
async fn integration_real_claude_five_runs() {
    if std::env::var("FABRO_LIVE").as_deref() != Ok("1") {
        eprintln!("skipped: set FABRO_LIVE=1 to run");
        return;
    }

    let runner = ClaudeRunner::new(RunnerConfig::new("claude"));
    let mut wall_times: Vec<Duration> = Vec::new();

    for i in 0..5 {
        let start = std::time::Instant::now();
        let resp = runner
            .run("Say OK")
            .await
            .expect("real claude should succeed");
        let elapsed = start.elapsed();
        eprintln!("run {}: {:?} — {:?}", i + 1, elapsed, resp.result);
        wall_times.push(elapsed);
    }

    wall_times.sort();
    let median = wall_times[2];
    eprintln!(
        "wall times: {:?}",
        wall_times
            .iter()
            .map(|d| format!("{d:.2?}"))
            .collect::<Vec<_>>()
    );
    eprintln!("median wall time: {median:.2?}");
}
