use rusqlite::OptionalExtension;
use serde::Serialize;

use super::{ComposeError, DraftContent, ForwardedFile, Kind, signature};
use crate::{gmail, messages::SOURCE, storage::Database};

/// A draft to begin, not saved yet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Started {
    pub account_id: i64,
    pub content: DraftContent,
}

struct Original {
    account_id: i64,
    own: String,
    remote_id: String,
    sender: String,
    subject: String,
    to: Vec<String>,
    cc: Vec<String>,
}

/// A new mail from an account, or the reply to or the forward of a message, from its account,
/// with the recipients and the subject filled in.
pub fn start(
    database: &Database,
    kind: Kind,
    message_id: Option<i64>,
    account_id: i64,
) -> Result<Started, ComposeError> {
    let original = match (kind, message_id) {
        (Kind::New, _) | (_, None) => None,
        (_, Some(id)) => original(database, id)?,
    };
    let account_id = original.as_ref().map_or(account_id, |o| o.account_id);
    let signature = signature(database, account_id)?;
    let Some(original) = original else {
        return Ok(Started {
            account_id,
            content: empty(Kind::New, None, true),
        });
    };
    let mut content = empty(kind, Some(original.remote_id.clone()), signature.on_replies);
    let others = |list: &[String]| -> Vec<String> {
        list.iter()
            .filter(|address| !is_own(address, &original.own))
            .cloned()
            .collect()
    };
    let from_me = is_own(&original.sender, &original.own);
    match kind {
        Kind::New => {}
        Kind::Reply if from_me => content.to = original.to.clone(),
        Kind::Reply => content.to = vec![original.sender.clone()],
        Kind::ReplyAll => {
            let mut to = if from_me {
                vec![]
            } else {
                vec![original.sender.clone()]
            };
            to.extend(others(&original.to));
            content.to = to;
            content.cc = others(&original.cc);
        }
        Kind::Forward => {
            content.forwarded = gmail::attachments(database, message_id.unwrap_or_default())?
                .into_iter()
                .filter(|attachment| !attachment.is_inline)
                .map(|attachment| ForwardedFile {
                    name: attachment.file_name,
                    mime_type: attachment.mime_type,
                    size_bytes: attachment
                        .size_bytes
                        .and_then(|size| u64::try_from(size).ok()),
                })
                .collect();
        }
    }
    content.subject = subject(kind, &original.subject);
    Ok(Started {
        account_id,
        content,
    })
}

fn empty(kind: Kind, original: Option<String>, signature: bool) -> DraftContent {
    DraftContent {
        kind,
        original,
        to: vec![],
        cc: vec![],
        bcc: vec![],
        subject: String::new(),
        html: String::new(),
        signature,
        files: vec![],
        forwarded: vec![],
        inline_quote: false,
    }
}

fn original(database: &Database, id: i64) -> Result<Option<Original>, ComposeError> {
    let connection = database.connection();
    let found = connection
        .query_row(
            &format!(
                "SELECT a.id, a.email, m.remote_message_id, m.sender_name, m.sender_address,
                        m.subject
                 FROM {SOURCE} WHERE m.id = ?1"
            ),
            [id],
            |row| {
                Ok(Original {
                    account_id: row.get(0)?,
                    own: row.get(1)?,
                    remote_id: row.get(2)?,
                    sender: mailbox(&row.get::<_, String>(3)?, &row.get::<_, String>(4)?),
                    subject: row.get(5)?,
                    to: vec![],
                    cc: vec![],
                })
            },
        )
        .optional()?;
    let Some(mut original) = found else {
        return Ok(None);
    };
    let mut recipients = connection.prepare(
        "SELECT kind, name, address FROM cache.message_recipients
         WHERE message_id = ?1 AND kind IN ('to', 'cc') ORDER BY position, kind",
    )?;
    for recipient in recipients.query_map([id], |row| {
        Ok((
            row.get::<_, String>(0)?,
            mailbox(&row.get::<_, String>(1)?, &row.get::<_, String>(2)?),
        ))
    })? {
        let (kind, address) = recipient?;
        match kind.as_str() {
            "to" => original.to.push(address),
            _ => original.cc.push(address),
        }
    }
    Ok(Some(original))
}

/// `Name <address>`, the name quoted when it holds what addresses use.
fn mailbox(name: &str, address: &str) -> String {
    let name = name.trim();
    if name.is_empty() || name == address {
        address.to_string()
    } else if name.contains([',', ';', '<', '>', '"', '@', '(', ')', ':']) {
        format!("\"{}\" <{address}>", name.replace(['"', '\\'], ""))
    } else {
        format!("{name} <{address}>")
    }
}

fn is_own(mailbox: &str, own: &str) -> bool {
    let address = mailbox
        .rsplit_once('<')
        .map_or(mailbox, |(_, rest)| rest.trim_end_matches('>'));
    address.trim().eq_ignore_ascii_case(own)
}

/// The subject with the prefix of a reply or a forward, unless it has one already.
fn subject(kind: Kind, subject: &str) -> String {
    let (prefix, known): (&str, &[&str]) = match kind {
        Kind::New => return subject.to_string(),
        Kind::Reply | Kind::ReplyAll => ("Re: ", &["re:", "r:"]),
        Kind::Forward => ("Fwd: ", &["fwd:", "fw:", "i:"]),
    };
    let lower = subject.trim_start().to_lowercase();
    if known.iter().any(|known| lower.starts_with(known)) {
        subject.to_string()
    } else {
        format!("{prefix}{subject}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_a_mailbox_as_mail_programs_read_it() {
        assert_eq!(mailbox("", "a@b.it"), "a@b.it");
        assert_eq!(mailbox("Ada", "a@b.it"), "Ada <a@b.it>");
        assert_eq!(mailbox("Rossi, Ada", "a@b.it"), "\"Rossi, Ada\" <a@b.it>");
        assert!(is_own("Ada <ADA@b.it>", "ada@b.it"));
        assert!(!is_own("bob@b.it", "ada@b.it"));
    }

    #[test]
    fn adds_the_prefix_once() {
        assert_eq!(subject(Kind::Reply, "Fattura"), "Re: Fattura");
        assert_eq!(subject(Kind::ReplyAll, "R: Fattura"), "R: Fattura");
        assert_eq!(subject(Kind::Forward, "Fattura"), "Fwd: Fattura");
        assert_eq!(subject(Kind::Forward, "I: Fattura"), "I: Fattura");
    }
}
