use sha2::{Digest, Sha256};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MailProviderKind {
    Gmail,
    Imap,
}

impl MailProviderKind {
    /// As stored in the databases and in exports.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Gmail => "gmail",
            Self::Imap => "imap",
        }
    }

    /// The same address gives the same value on every computer, so that an import finds its account.
    pub fn account_fingerprint(&self, email: &str) -> String {
        let address = email.trim().to_lowercase();
        format!(
            "{:x}",
            Sha256::digest(format!("{}:{address}", self.as_str()))
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageKey {
    pub provider: MailProviderKind,
    pub account_fingerprint: String,
    pub remote_message_id: String,
    pub rfc_message_id: Option<String>,
}

impl MessageKey {
    /// Local data (tags, notes) follows a message across re-syncs of one account, never to another.
    pub fn matches(&self, other: &MessageKey) -> bool {
        self.same_account(other)
            && (self.remote_message_id == other.remote_message_id
                || self.same_rfc_message_id(other))
    }

    /// The same email in another account: an import proposes the link and the user confirms it.
    pub fn is_cross_account_candidate(&self, other: &MessageKey) -> bool {
        !self.same_account(other) && self.same_rfc_message_id(other)
    }

    fn same_account(&self, other: &MessageKey) -> bool {
        self.provider == other.provider && self.account_fingerprint == other.account_fingerprint
    }

    fn same_rfc_message_id(&self, other: &MessageKey) -> bool {
        match (&self.rfc_message_id, &other.rfc_message_id) {
            (Some(a), Some(b)) => !a.is_empty() && a.eq_ignore_ascii_case(b),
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
    fn fingerprints_an_address_whatever_its_case() {
        let gmail = MailProviderKind::Gmail.account_fingerprint("ada@example.com");
        assert_eq!(
            MailProviderKind::Gmail.account_fingerprint(" Ada@Example.com"),
            gmail
        );
        assert_ne!(
            MailProviderKind::Imap.account_fingerprint("ada@example.com"),
            gmail
        );
    }

    #[test]
    fn matches_same_provider_account_and_remote_id() {
        let a = gmail_key("msg-1", None);
        let b = gmail_key("msg-1", None);
        assert!(a.matches(&b));
    }

    #[test]
    fn falls_back_to_case_insensitive_rfc_message_id_within_the_account() {
        let a = gmail_key("msg-1", Some("<ABC@example.com>"));
        let b = gmail_key("msg-2", Some("<abc@example.com>"));
        assert!(a.matches(&b));
        assert!(!a.is_cross_account_candidate(&b));
    }

    #[test]
    fn keeps_the_same_email_of_two_accounts_apart() {
        let a = gmail_key("msg-1", Some("<abc@example.com>"));
        let b = MessageKey {
            account_fingerprint: "acct-2".to_string(),
            ..a.clone()
        };
        assert!(!a.matches(&b));
        assert!(a.is_cross_account_candidate(&b));
    }

    #[test]
    fn does_not_match_when_rfc_message_id_is_empty() {
        let a = gmail_key("msg-1", Some(""));
        let b = gmail_key("msg-2", Some(""));
        assert!(!a.matches(&b));
    }
}
