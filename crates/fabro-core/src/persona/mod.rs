pub mod error;
pub mod types;

pub use error::PersonaError;
pub use types::{
    AgentConfig, AgentId, AuthorityLevel, BriefingConfig, Capability, PersonaConfig,
    PersonalityConfig, VoiceConfig,
};

/// Parse and validate a persona config from a YAML string.
pub fn from_str(text: &str) -> Result<PersonaConfig, PersonaError> {
    let config: PersonaConfig = serde_yaml_ng::from_str(text)?;
    config.validate()?;
    Ok(config)
}

/// Load, parse and validate a persona config from a YAML file.
pub fn load(path: &std::path::Path) -> Result<PersonaConfig, PersonaError> {
    let text = std::fs::read_to_string(path).map_err(|source| PersonaError::Io {
        path: path.to_owned(),
        source,
    })?;
    from_str(&text)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Minimal single-agent YAML block used by several tests (head authority).
    const JARVIS_YAML: &str = r#"
agents:
  jarvis:
    display_name: Jarvis
    role: Founder, CEO, CTO
    authority: head
    capabilities: []
    personality:
      tone: direct
      verbosity: low
      style_skill: null
    voice:
      engine: voicestudio
      reference_clip: null
      speed: 1.0
      emotion: 0.4
    briefing: null
"#;

    /// The committed example file must load and pass validation.
    #[test]
    fn example_file_loads() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let path = root.join("../../config/persona.example.yaml");
        load(&path).expect("persona.example.yaml should load and validate without errors");
    }

    /// Parsing the same YAML with only the display_name changed produces configs
    /// with identical agent IDs, proving that the YAML map key — not the
    /// display_name — is what persists.
    #[test]
    fn rename_does_not_change_id() {
        let yaml_v2 = JARVIS_YAML.replace("display_name: Jarvis", "display_name: ARIA");

        let config_v1 = from_str(JARVIS_YAML).unwrap();
        let config_v2 = from_str(&yaml_v2).unwrap();

        // Both parses yield the same set of agent IDs.
        let ids_v1: Vec<_> = config_v1.agents.keys().collect();
        let ids_v2: Vec<_> = config_v2.agents.keys().collect();
        assert_eq!(
            ids_v1, ids_v2,
            "agent IDs must not change when display_name is renamed"
        );

        // Lookup by the original ID works in the renamed config.
        let id = AgentId("jarvis".to_owned());
        assert_eq!(config_v1.agents[&id].display_name, "Jarvis");
        assert_eq!(config_v2.agents[&id].display_name, "ARIA");
    }

    /// serde_yaml_ng silently keeps the last value when a YAML map has duplicate
    /// keys — it does not error on its own. The `deserialize_agents` visitor in
    /// `PersonaConfig` enforces uniqueness by checking the map before inserting
    /// each key and returning a serde error if the key already exists.
    #[test]
    fn duplicate_id_rejected() {
        let yaml = r#"
agents:
  jarvis:
    display_name: Jarvis
    role: Founder, CEO, CTO
    authority: head
    capabilities: []
    personality:
      tone: direct
      verbosity: low
      style_skill: null
    voice:
      engine: voicestudio
      reference_clip: null
      speed: 1.0
      emotion: 0.4
    briefing: null
  jarvis:
    display_name: Duplicate
    role: Duplicate Head
    authority: head
    capabilities: []
    personality:
      tone: direct
      verbosity: low
      style_skill: null
    voice:
      engine: voicestudio
      reference_clip: null
      speed: 1.0
      emotion: 0.4
    briefing: null
"#;
        let result = from_str(yaml);
        assert!(
            matches!(result, Err(PersonaError::Parse(_))),
            "expected Parse error for duplicate agent id, got {result:?}"
        );
    }

    /// A config with no head agent must be rejected with the right count.
    #[test]
    fn no_head_agent_rejected() {
        let yaml = r#"
agents:
  atlas:
    display_name: Atlas
    role: Head of Research
    authority: l0_read
    capabilities: []
    personality:
      tone: precise
      verbosity: medium
      style_skill: null
    voice:
      engine: voicestudio
      reference_clip: null
      speed: 1.0
      emotion: 0.3
    briefing: null
"#;
        let result = from_str(yaml);
        assert!(
            matches!(result, Err(PersonaError::InvalidHeadCount(0))),
            "expected InvalidHeadCount(0), got {result:?}"
        );
    }

    /// A config with two head agents must be rejected with the right count.
    #[test]
    fn two_head_agents_rejected() {
        let yaml = r#"
agents:
  jarvis:
    display_name: Jarvis
    role: Founder, CEO, CTO
    authority: head
    capabilities: []
    personality:
      tone: direct
      verbosity: low
      style_skill: null
    voice:
      engine: voicestudio
      reference_clip: null
      speed: 1.0
      emotion: 0.4
    briefing: null
  jarvis2:
    display_name: Jarvis2
    role: Duplicate Head
    authority: head
    capabilities: []
    personality:
      tone: direct
      verbosity: low
      style_skill: null
    voice:
      engine: voicestudio
      reference_clip: null
      speed: 1.0
      emotion: 0.4
    briefing: null
"#;
        let result = from_str(yaml);
        assert!(
            matches!(result, Err(PersonaError::InvalidHeadCount(2))),
            "expected InvalidHeadCount(2), got {result:?}"
        );
    }

    /// An unknown authority value must produce a parse error, not a panic.
    #[test]
    fn unknown_authority_rejected() {
        let yaml = JARVIS_YAML.replace("authority: head", "authority: wizard");
        let result = from_str(&yaml);
        assert!(
            matches!(result, Err(PersonaError::Parse(_))),
            "expected Parse error for unknown authority level, got {result:?}"
        );
    }

    /// An ID that starts with a digit must be rejected.
    #[test]
    fn invalid_id_rejected() {
        let yaml = r#"
agents:
  1jarvis:
    display_name: Jarvis
    role: Founder, CEO, CTO
    authority: head
    capabilities: []
    personality:
      tone: direct
      verbosity: low
      style_skill: null
    voice:
      engine: voicestudio
      reference_clip: null
      speed: 1.0
      emotion: 0.4
    briefing: null
"#;
        let result = from_str(yaml);
        assert!(
            matches!(result, Err(PersonaError::InvalidId(ref s)) if s == "1jarvis"),
            "expected InvalidId(\"1jarvis\"), got {result:?}"
        );
    }
}
