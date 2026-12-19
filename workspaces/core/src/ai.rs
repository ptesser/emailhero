#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AiProviderKind {
    Ollama,
    Cloud { provider_id: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AiPolicy {
    pub provider: AiProviderKind,
    pub cloud_opt_in: bool,
}

impl Default for AiPolicy {
    fn default() -> Self {
        Self {
            provider: AiProviderKind::Ollama,
            cloud_opt_in: false,
        }
    }
}

impl AiPolicy {
    pub fn allows_network_egress(&self) -> bool {
        matches!(self.provider, AiProviderKind::Cloud { .. }) && self.cloud_opt_in
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_to_local_ollama_without_egress() {
        let policy = AiPolicy::default();
        assert_eq!(policy.provider, AiProviderKind::Ollama);
        assert!(!policy.allows_network_egress());
    }

    #[test]
    fn requires_explicit_opt_in_for_cloud_provider() {
        let denied = AiPolicy {
            provider: AiProviderKind::Cloud {
                provider_id: "example".to_string(),
            },
            cloud_opt_in: false,
        };
        assert!(!denied.allows_network_egress());

        let allowed = AiPolicy {
            cloud_opt_in: true,
            ..denied
        };
        assert!(allowed.allows_network_egress());
    }
}
