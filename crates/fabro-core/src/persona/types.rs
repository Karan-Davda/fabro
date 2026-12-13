use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::ops::Deref;

use serde::de::{self, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};

use super::PersonaError;

/// Stable identifier for an agent. The database and all log entries store this
/// string. Renaming an agent (changing its `display_name`) never touches it.
///
/// Valid form: `[a-z][a-z0-9_]*` — lowercase letters, digits, underscore,
/// starting with a letter.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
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

pub(super) fn is_valid_id(id: &str) -> bool {
    let mut chars = id.chars();
    match chars.next() {
        Some(c) if c.is_ascii_lowercase() => {}
        _ => return false,
    }
    chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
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

/// Modifiers that extend or constrain an agent's base authority.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Capability {
    /// Can veto any content item before Gate 2. Only Karan can override.
    Veto,
    /// Write access is limited to staging containers and sandboxes.
    /// Production config, keys, and accounts are never touched.
    SandboxOnly,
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
    /// Extra powers or constraints layered on top of `authority`.
    pub capabilities: BTreeSet<Capability>,
    pub personality: PersonalityConfig,
    pub voice: VoiceConfig,
    pub briefing: Option<BriefingConfig>,
}

/// Full persona configuration. The map key is the stable agent ID.
/// BTreeMap gives deterministic iteration order across all runs.
/// Duplicate keys are rejected during deserialization via a custom visitor.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersonaConfig {
    #[serde(deserialize_with = "deserialize_agents")]
    pub agents: BTreeMap<AgentId, AgentConfig>,
}

fn deserialize_agents<'de, D>(d: D) -> Result<BTreeMap<AgentId, AgentConfig>, D::Error>
where
    D: Deserializer<'de>,
{
    struct AgentMapVisitor;

    impl<'de> Visitor<'de> for AgentMapVisitor {
        type Value = BTreeMap<AgentId, AgentConfig>;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("a map of agent configurations with unique IDs")
        }

        fn visit_map<A: MapAccess<'de>>(self, mut access: A) -> Result<Self::Value, A::Error> {
            let mut map = BTreeMap::new();
            while let Some(key) = access.next_key::<AgentId>()? {
                if map.contains_key(&key) {
                    return Err(de::Error::custom(format!("duplicate agent id: {key}")));
                }
                let value = access.next_value()?;
                map.insert(key, value);
            }
            Ok(map)
        }
    }

    d.deserialize_map(AgentMapVisitor)
}

impl PersonaConfig {
    /// Checks structural invariants: valid IDs and exactly one `head` agent.
    pub fn validate(&self) -> Result<(), PersonaError> {
        for id in self.agents.keys() {
            if !is_valid_id(&id.0) {
                return Err(PersonaError::InvalidId(id.0.clone()));
            }
        }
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
