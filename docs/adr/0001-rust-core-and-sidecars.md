# ADR 0001: Rust core, language-specific sidecars, and project-local tooling

**Status:** Accepted — 2026-12-09

---

## Context

Fabro needs a long-running background process (voice loop, event bus, websocket
feed), a content pipeline that invokes external processes, compile-time SQL query
validation, and two sidecar categories where the Rust ecosystem has no viable
production option: graph-memory engines (Cognee is Python-first) and TTS engines
(VoiceStudio is AGPL; Chatterbox is Python-first).

The builder is Claude Code. The orchestrator drives Claude headless. The official
Anthropic Agent SDK has no Rust binding.

---

## Decisions

### 1. Rust for every core crate

**Voice loop and event bus** run continuously. A garbage-collected runtime introduces
unpredictable pauses that show up as audio glitches and missed websocket frames.
Rust gives memory safety without a GC.

**`sqlx`** checks queries against the live Postgres schema at compile time using
`query!` macros. A schema migration that breaks a query is a compile error, not a
runtime panic at 2 AM.

**Crate split keeps tests cheap.** `fabro-core` holds domain types with no I/O.
Its tests need no Tokio runtime, no database, no network. `fabro-store` owns all
Postgres access; it can be tested against a real database in CI without touching
the domain layer.

**`thiserror` in libraries, `anyhow` in binaries.** Libraries expose typed errors
that callers can match on variants — `thiserror` derives `impl std::error::Error`
without erasing the type. Binaries and application-entry-point crates use `anyhow`
for ergonomic `?`-propagation where the final caller is a human reading a log
message, not another library pattern-matching on a variant.

**`unsafe_code = "forbid"` at the workspace level.** Any `unsafe {}` block is a
compile error across the whole project by default. A crate that genuinely needs
unsafe (e.g., an ONNX binding wrapper) opts in with `[lints.rust] unsafe_code =
"allow"` in its own `Cargo.toml`, with a comment explaining why. This makes unsafe
usage a deliberate, visible decision rather than an oversight.

### 2. Python and TypeScript only in sidecars

Cognee, VoiceStudio/Chatterbox, and Remotion are Python- or TypeScript-first with
no production-quality Rust equivalents that meet the design requirements.

Each sidecar sits behind an HTTP adapter. The Rust core sends a typed request and
receives a typed response. The core never imports sidecar code and cannot
accidentally acquire an AGPL transitive dependency. VoiceStudio being AGPL is
therefore not a problem: it is called over HTTP only, never compiled into the binary.

New sidecar languages require an ADR update and explicit approval (see `CLAUDE.md`).

### 3. `claude -p` subprocess for orchestration

The Anthropic Agent SDK has no Rust binding. The documented path for non-SDK
runtimes is `claude --print --output-format json`, which writes a structured JSON
result to stdout. The orchestrator spawns this process, reads stdout, and parses
the result with `serde_json`.

**Why this is not a hack.** It is Anthropic's official supported route for
languages without an SDK. Claude Code's full skill, hook, and subagent system
works through this interface without re-implementation.

**Decoupling.** The Rust binary is not compiled against an SDK. An SDK update does
not require recompiling the orchestrator; only the `claude` binary in devbox needs
updating.

**Cost.** Process-spawn overhead is roughly 50–100 ms per invocation. This is
acceptable for a content pipeline where each invocation does seconds to minutes
of meaningful work. It would not be acceptable for a low-latency hot path.
Pipeline throughput will be measured in session 5 and the decision revisited
if the cost proves prohibitive.

### 4. Project-local tooling via devbox

`devbox.lock` pins a nixpkgs commit. Every developer and every CI run resolves
tools from that same commit. No `brew install`, no `npm install -g`, no
`pip install --user`.

**Two independent pins are both required:**

- `devbox.lock` pins the **rustup binary** (version 1.29.3 from nixpkgs). This
  ensures everyone gets the same rustup binary.
- `rust-toolchain.toml` pins the **toolchain** (`1.100.1`) that rustup downloads
  and activates from the pinned toolchain registry.

`channel = "stable"` in `rust-toolchain.toml` is not a pin — it resolves to
whatever stable exists on the day rustup runs. The specific version string
`"1.100.1"` is the correct form.

The `.toolchain/` directory (gitignored) keeps cargo and pnpm caches inside the
project so multiple projects on the same machine never interfere with each other.

---

## Consequences

- Any new tool requires `devbox add` approval (see `CLAUDE.md`).
- A new sidecar language requires an update to this ADR.
- AGPL code must never be imported; it may only be called over HTTP.
- Subprocess cost for `claude --print` will be profiled in session 5.
- The `rust-toolchain.toml` channel version must be updated manually when the
  project moves to a new stable release.
