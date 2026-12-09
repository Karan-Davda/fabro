# Fabro
Personal content and engineering platform. Design doc: docs/design.md

## Hard rules
- Every tool comes from devbox.json. Never brew install, pip install --user,
  npm install -g or curl-pipe installers. Need a tool? Propose `devbox add`.
- New platform code goes in Rust (crates/ or apps/desktop). Python or TypeScript
  only inside sidecars/, and only when no Rust option exists. Ask first.
- Never copy code from vendor/ or any external repo into this repo. Write adapters.
- External tools are called as separate processes (CLI or HTTP). Never import AGPL code.
- No secrets in the repo. Config reads from ~/.config/fabro/.env.
- No public action (post, DM, comment) without a Gate 2 approval record.
- Every new external tool gets a THIRD_PARTY.md entry and a pinned commit.

## Stack
Rust stable: tokio, axum, sqlx, serde, reqwest, tracing, thiserror/anyhow.
Tauri for the desktop app. React + TypeScript for the dashboard UI.
Sidecars: Python 3.12 + uv, TypeScript + pnpm.
All commands run inside `devbox shell`.

## Commands
- Rust: cargo fmt --check | cargo clippy -- -D warnings | cargo test
- DB: docker compose up -d postgres | sqlx migrate run
- Dashboard: pnpm --dir apps/dashboard test
- Sidecars: uv run pytest (inside each Python sidecar)

## Workflow
Plan first for anything over ~50 lines. One feature per branch. Tests with every change.
No unwrap() outside tests. Errors use thiserror in libraries, anyhow in binaries.