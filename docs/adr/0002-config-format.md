# ADR 0002: YAML for persona config, serde_yaml_ng as the parser

**Status:** Accepted — 2026-12-12

---

## Context

Phase 0 requires a `persona.yaml` file that holds the display name, role,
authority level, voice settings, and personality of Jarvis and the twelve
team agents. The design doc (`docs/design.md`) already names the file
`persona.yaml` and shows its structure in YAML syntax.

`serde_yaml`, the dominant YAML crate in the Rust ecosystem, was archived by
its author in March 2024. Using an archived crate means no security patches,
no compatibility fixes for future serde releases, and a flag in every
dependency audit. We must choose a replacement.

---

## Decisions

### 1. Keep YAML; do not switch to TOML

TOML is well-suited to flat or lightly-nested config and is maintained by
the Cargo team, which makes it the highest-confidence option on pure
maintenance grounds.

However, switching to TOML at this point would require:

- Renaming `config/persona.yaml` to `config/persona.toml` and updating
  the design doc's examples.
- Renaming `config/providers.yaml` (already created) and updating its
  references.
- Rewriting all the YAML examples in `docs/design.md`.

The design doc is a contract, not an implementation detail. Rewriting it in
session 4 to satisfy a tooling preference adds churn without changing
behaviour. TOML offers no meaningful advantage for this config's shape:
the persona file is human-edited, deeply nested (voice blocks, personality
blocks, briefing include lists), and read once at startup. YAML handles
all of that naturally.

If the config format needs to change in the future — for example, to merge
persona and providers into a single document, or to support env-var
interpolation — a fresh ADR will cover it.

### 2. Use `serde_yaml_ng 0.10` as the parser

`serde_yaml_ng` is the actively maintained community fork of `serde_yaml`.
It was created specifically to continue maintenance after the original was
archived. It keeps the same public API (`from_str`, `to_string`,
`from_reader`), so the integration is identical to what `serde_yaml` would
have been.

Alternatives considered:

| Crate | Why not chosen |
|---|---|
| `serde_yaml` (archived) | No future security or compatibility patches |
| `figment` | Config-management framework; more power than needed for a single file read at startup, adds indirect YAML dependency anyway |
| `yaml-rust2` + hand-rolled serde | Unnecessary complexity; serde_yaml_ng already wraps it |
| `toml` | See decision 1 |

`serde_yaml_ng` has a known limitation inherited from `serde_yaml`: it does
not support `serde`'s `flatten` attribute in some edge cases. The persona
config does not use `flatten`, so this is not a concern here.

---

## Consequences

- `fabro-core` gains a dependency on `serde_yaml_ng`. All persona parsing
  stays inside `fabro-core::persona`.
- If `serde_yaml_ng` itself becomes unmaintained, the migration path is
  `yaml-rust2` or switching the file format at that time (a new ADR).
- The two independent pins (devbox.lock + rust-toolchain.toml) already
  cover the Rust toolchain; `Cargo.lock` pins the `serde_yaml_ng` version.
  Updating it is a deliberate `cargo update -p serde_yaml_ng` command, not
  an automatic step.
- `providers.yaml` and any future config files in `config/` follow the same
  format decision: YAML parsed via `serde_yaml_ng`.
