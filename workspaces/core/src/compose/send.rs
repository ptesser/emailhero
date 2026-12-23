use std::{fs, path::Path, sync::atomic::AtomicBool};

use lettre::{
    Message,
    message::{Attachment, Mailbox, MultiPart, header::ContentType},
};
use thiserror::Error;

use super::{ComposeError, DraftContent, Kind, delete_draft, draft, files::copy_path};
use crate::{
    auth::google::GoogleEndpoints,
    gmail::{self, Outbox, Pace, SyncError},
    secrets::SecretStore,
    storage::Database,
};

/// Gmail refuses a message whose files and text weigh more.
pub const MAX_BYTES: u64 = 25 * 1024 * 1024;
const TEXT_WIDTH: usize = 78;

#[derive(Debug, Error)]
pub enum SendError {
    #[error(transparent)]
    Compose(#[from] ComposeError),
    #[error(transparent)]
    Gmail(#[from] SyncError),
    #[error("the message has no recipient")]
    NoRecipient,
    #[error("not a valid address: {0}")]
    InvalidAddress(String),
    #[error("the message weighs more than Gmail accepts")]
    TooLarge,
    #[error("a file to send is gone: {0}")]
    MissingFile(String),
    #[error("cannot write the message: {0}")]
    Mime(String),
}

struct File {
    name: String,
    mime_type: String,
    bytes: Vec<u8>,
}

/// Sends a draft with `html` as its body, as the reader will see it: what the user wrote, the
/// signature and the quoted message. The draft and its copies of files are gone after.
pub fn send(
    database: &Database,
    secrets: &dyn SecretStore,
    endpoints: &GoogleEndpoints,
    outgoing: &Path,
    draft_id: i64,
    html: &str,
    cancelled: &AtomicBool,
) -> Result<(), SendError> {
    send_at_pace(
        database,
        secrets,
        endpoints,
        outgoing,
        draft_id,
        html,
        cancelled,
        Pace::default(),
    )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn send_at_pace(
    database: &Database,
    secrets: &dyn SecretStore,
    endpoints: &GoogleEndpoints,
    outgoing: &Path,
    draft_id: i64,
    html: &str,
    cancelled: &AtomicBool,
    pace: Pace,
) -> Result<(), SendError> {
    let draft = draft(database, draft_id)?.ok_or(ComposeError::UnknownDraft)?;
    let content = &draft.content;
    if [&content.to, &content.cc, &content.bcc]
        .iter()
        .all(|list| list.is_empty())
    {
        return Err(SendError::NoRecipient);
    }
    let announced = content
        .files
        .iter()
        .map(|file| file.size_bytes)
        .sum::<u64>()
        + content
            .forwarded
            .iter()
            .filter_map(|file| file.size_bytes)
            .sum::<u64>();
    check_size(announced, html)?;
    let mut outbox = Outbox::open(
        database,
        secrets,
        endpoints,
        draft.account_id,
        cancelled,
        pace,
    )?;
    let original = match &content.original {
        Some(id) => gmail::original(database, draft.account_id, id)?,
        None => None,
    };
    let mut files = local_files(outgoing, content)?;
    files.extend(forwarded_files(&mut outbox, content)?);
    check_size(files.iter().map(|file| file.bytes.len() as u64).sum(), html)?;
    let sender = outbox.sender()?;
    let raw = mime(
        sender,
        content,
        original.as_ref().and_then(|o| o.rfc_message_id.as_deref()),
        html,
        files,
    )?;
    outbox.send(&raw, original.as_ref().and_then(|o| o.thread.as_deref()))?;
    delete_draft(database, outgoing, draft_id)?;
    Ok(())
}

fn check_size(files: u64, html: &str) -> Result<(), SendError> {
    if files + html.len() as u64 > MAX_BYTES {
        return Err(SendError::TooLarge);
    }
    Ok(())
}

/// Read only from the outgoing folder, where `attach` put them.
fn local_files(outgoing: &Path, content: &DraftContent) -> Result<Vec<File>, SendError> {
    content
        .files
        .iter()
        .map(|file| {
            let bytes = copy_path(outgoing, &file.id)
                .and_then(|path| fs::read(path).ok())
                .ok_or_else(|| SendError::MissingFile(file.name.clone()))?;
            Ok(File {
                name: file.name.clone(),
                mime_type: mime_guess::from_path(&file.name)
                    .first_or_octet_stream()
                    .to_string(),
                bytes,
            })
        })
        .collect()
}

fn forwarded_files(outbox: &mut Outbox, content: &DraftContent) -> Result<Vec<File>, SendError> {
    let Some(original) = content.original.as_deref() else {
        return Ok(vec![]);
    };
    if content.kind != Kind::Forward || content.forwarded.is_empty() {
        return Ok(vec![]);
    }
    let wanted: Vec<_> = content
        .forwarded
        .iter()
        .map(|file| (file.name.as_str(), file.size_bytes))
        .collect();
    outbox
        .files_of(original, &wanted)?
        .into_iter()
        .zip(&content.forwarded)
        .map(|(bytes, file)| {
            Ok(File {
                name: file.name.clone(),
                mime_type: file.mime_type.clone(),
                bytes: bytes.ok_or_else(|| SendError::MissingFile(file.name.clone()))?,
            })
        })
        .collect()
}

fn mime(
    (name, email): (String, String),
    content: &DraftContent,
    answers: Option<&str>,
    html: &str,
    files: Vec<File>,
) -> Result<Vec<u8>, SendError> {
    let from = Mailbox::new(
        (!name.is_empty()).then_some(name),
        email
            .parse()
            .map_err(|_| SendError::InvalidAddress(email.clone()))?,
    );
    let mut builder = Message::builder()
        .from(from)
        .subject(content.subject.as_str())
        .keep_bcc();
    for to in &content.to {
        builder = builder.to(address(to)?);
    }
    for cc in &content.cc {
        builder = builder.cc(address(cc)?);
    }
    for bcc in &content.bcc {
        builder = builder.bcc(address(bcc)?);
    }
    if let Some(id) = answers {
        builder = builder
            .in_reply_to(id.to_string())
            .references(id.to_string());
    }
    let text = html2text::from_read(html.as_bytes(), TEXT_WIDTH).unwrap_or_default();
    let alternative = MultiPart::alternative_plain_html(text, html.to_string());
    let body = if files.is_empty() {
        alternative
    } else {
        files.into_iter().try_fold(
            MultiPart::mixed().multipart(alternative),
            |body, file| -> Result<_, SendError> {
                let mime_type = ContentType::parse(&file.mime_type)
                    .unwrap_or_else(|_| ContentType::parse("application/octet-stream").unwrap());
                Ok(body.singlepart(Attachment::new(file.name).body(file.bytes, mime_type)))
            },
        )?
    };
    let message = builder
        .multipart(body)
        .map_err(|error| SendError::Mime(error.to_string()))?;
    Ok(message.formatted())
}

fn address(text: &str) -> Result<Mailbox, SendError> {
    text.trim()
        .parse()
        .map_err(|_| SendError::InvalidAddress(text.to_string()))
}
