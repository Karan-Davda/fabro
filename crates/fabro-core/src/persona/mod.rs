pub mod error;
pub mod types;

pub use error::PersonaError;
pub use types::{
    AgentConfig, AgentId, AuthorityLevel, BriefingConfig, PersonaConfig, PersonalityConfig,
    VoiceConfig,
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

    /// The committed example file must load and pass validation.
    #[test]
    fn example_file_loads() {
        let path = std::path::Path::new("../../config/persona.example.yaml");
        load(path).expect("persona.example.yaml should load and validate without errors");
    }

    /// Changing display_name must leave the agent's map key (stable ID) unchanged.
    #[test]
    fn rename_does_not_change_id() {
        let yaml = r#"
agents:
  jarvis:
    display_name: Jarvis
    role: Founder, CEO, CTO
    authority: head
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
        let mut config = from_str(yaml).unwrap();
        let id = AgentId("jarvis".to_owned());
        assert_eq!(config.agents[&id].display_name, "Jarvis");

        config.agents.get_mut(&id).unwrap().display_name = "ARIA".to_owned();

        // The map key (stable ID) is unchanged after the rename.
        assert!(config.agents.contains_key(&id));
        assert_eq!(config.agents[&id].display_name, "ARIA");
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
        let yaml = r#"
agents:
  jarvis:
    display_name: Jarvis
    role: Founder, CEO, CTO
    authority: wizard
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
            "expected Parse error for unknown authority level, got {result:?}"
        );
    }
}
