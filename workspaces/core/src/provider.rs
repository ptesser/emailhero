#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MailProviderKind {
    Gmail,
    Imap,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageKey {
    pub provider: MailProviderKind,
    pub account_fingerprint: String,
    pub remote_message_id: String,
    pub rfc_message_id: Option<String>,
}

impl MessageKey {
    /// Reconciles local records across re-syncs without relying on internal SQLite row IDs.
    pub fn matches(&self, other: &MessageKey) -> bool {
        if self.provider == other.provider
            && self.account_fingerprint == other.account_fingerprint
            && self.remote_message_id == other.remote_message_id
        {
            return true;
        }

        match (&self.rfc_message_id, &other.rfc_message_id) {
            (Some(a), Some(b)) if !a.is_empty() => a.eq_ignore_ascii_case(b),
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gmail_key(remote_id: &str, rfc_id: Option<&str>) -> MessageKey {
        MessageKey {
            provider: MailProviderKind::Gmail,
            account_fingerprint: "acct-1".to_string(),
            remote_message_id: remote_id.to_string(),
            rfc_message_id: rfc_id.map(str::to_string),
        }
    }

    #[test]
    fn matches_same_provider_account_and_remote_id() {
        let a = gmail_key("msg-1", None);
        let b = gmail_key("msg-1", None);
        assert!(a.matches(&b));
    }

    #[test]
    fn falls_back_to_case_insensitive_rfc_message_id() {
        let a = gmail_key("msg-1", Some("<ABC@example.com>"));
        let b = MessageKey {
            provider: MailProviderKind::Imap,
            account_fingerprint: "acct-2".to_string(),
            remote_message_id: "uid-42".to_string(),
            rfc_message_id: Some("<abc@example.com>".to_string()),
        };
        assert!(a.matches(&b));
    }

    #[test]
    fn does_not_match_when_rfc_message_id_is_empty() {
        let a = gmail_key("msg-1", Some(""));
        let b = gmail_key("msg-2", Some(""));
        assert!(!a.matches(&b));
    }
}
