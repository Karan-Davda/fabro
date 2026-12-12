use std::collections::HashMap;
use std::fmt;
use std::ops::Deref;

use serde::{Deserialize, Serialize};

use super::PersonaError;

/// Stable identifier for an agent. The database and all log entries store this
/// string. Renaming an agent (changing its `display_name`) never touches it.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct AgentId(pub String);

impl Deref for AgentId {
    type Target = str;
    fn deref(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for AgentId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Tool permissions enforced in code, independent of the agent's display name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuthorityLevel {
    /// The orchestrator — Jarvis. Exactly one per config.
    Head,
    /// Research and report only.
    L0Read,
    /// Create drafts and assets; nothing leaves the system.
    L1Draft,
    /// Change memory or staging.
    L2InternalWrite,
    /// Publish or message people; Gate 2 required.
    L3ExternalAction,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersonalityConfig {
    pub tone: String,
    pub verbosity: String,
    pub style_skill: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoiceConfig {
    pub engine: String,
    pub reference_clip: Option<String>,
    pub speed: f32,
    pub emotion: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BriefingConfig {
    pub on_launch: bool,
    pub max_seconds: u32,
    pub include: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentConfig {
    pub display_name: String,
    pub role: String,
    pub authority: AuthorityLevel,
    pub personality: PersonalityConfig,
    pub voice: VoiceConfig,
    pub briefing: Option<BriefingConfig>,
}

/// Full persona configuration. The map key is the stable agent ID.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersonaConfig {
    pub agents: HashMap<AgentId, AgentConfig>,
}

impl PersonaConfig {
    /// Checks structural invariants: exactly one `head` agent.
    pub fn validate(&self) -> Result<(), PersonaError> {
        let head_count = self
            .agents
            .values()
            .filter(|a| a.authority == AuthorityLevel::Head)
            .count();
        if head_count != 1 {
            return Err(PersonaError::InvalidHeadCount(head_count));
        }
        Ok(())
    }
}
