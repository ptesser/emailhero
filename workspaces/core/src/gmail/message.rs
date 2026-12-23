use base64::{
    Engine,
    alphabet::URL_SAFE,
    engine::{DecodePaddingMode, GeneralPurpose, GeneralPurposeConfig},
};
use encoding_rs::{Encoding, WINDOWS_1252};
use html2text::render::TrivialDecorator;
use mailparse::{MailAddr, addrparse};
use serde::Deserialize;

const BASE64: GeneralPurpose = GeneralPurpose::new(
    &URL_SAFE,
    GeneralPurposeConfig::new().with_decode_padding_mode(DecodePaddingMode::Indifferent),
);
// Wide enough that paragraphs are not broken in lines: the text is for searching.
const TEXT_WIDTH: usize = 1_000;

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ApiMessage {
    pub id: String,
    thread_id: Option<String>,
    pub label_ids: Vec<String>,
    snippet: String,
    internal_date: String,
    size_estimate: Option<i64>,
    payload: Part,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Part {
    part_id: String,
    mime_type: String,
    filename: String,
    headers: Vec<Header>,
    body: Body,
    parts: Vec<Part>,
}

#[derive(Debug, Deserialize)]
struct Header {
    name: String,
    value: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Body {
    size: i64,
    data: Option<String>,
    attachment_id: Option<String>,
}

/// A file a message carries, as Gmail lists it.
#[derive(Debug, PartialEq, Eq)]
pub struct ApiFile {
    pub file_name: String,
    pub size_bytes: i64,
    /// To download it, when its content is not given here.
    pub attachment_id: Option<String>,
    pub data: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Address {
    pub name: String,
    pub address: String,
}

#[derive(Debug, PartialEq, Eq)]
pub struct AttachmentPart {
    pub part_id: String,
    pub file_name: String,
    pub mime_type: String,
    pub size_bytes: i64,
    /// An image the body shows, such as a logo in a signature.
    pub is_inline: bool,
}

/// A message as `cache.db` stores it.
#[derive(Debug, Default)]
pub struct Message {
    pub remote_message_id: String,
    pub remote_thread_id: Option<String>,
    pub rfc_message_id: Option<String>,
    pub sender: Option<Address>,
    pub recipients: Vec<(&'static str, Address)>,
    pub subject: String,
    pub snippet: String,
    pub body_text: String,
    pub body_html: Option<String>,
    pub sent_at: i64,
    pub size_bytes: Option<i64>,
    pub label_ids: Vec<String>,
    pub attachments: Vec<AttachmentPart>,
}

impl From<ApiMessage> for Message {
    fn from(api: ApiMessage) -> Self {
        let mut message = Self {
            rfc_message_id: api.payload.header("Message-ID").map(str::to_string),
            sender: addresses(api.payload.header("From")).into_iter().next(),
            recipients: [("to", "To"), ("cc", "Cc"), ("bcc", "Bcc")]
                .into_iter()
                .flat_map(|(kind, header)| {
                    addresses(api.payload.header(header))
                        .into_iter()
                        .map(move |address| (kind, address))
                })
                .collect(),
            subject: api
                .payload
                .header("Subject")
                .unwrap_or_default()
                .to_string(),
            remote_message_id: api.id,
            remote_thread_id: api.thread_id,
            snippet: unescape(&api.snippet),
            sent_at: api.internal_date.parse().unwrap_or_default(),
            size_bytes: api.size_estimate,
            label_ids: api.label_ids,
            ..Self::default()
        };
        message.read_part(&api.payload);
        if message.body_text.trim().is_empty()
            && let Some(html) = &message.body_html
        {
            message.body_text = html_to_text(html).unwrap_or_else(|| message.snippet.clone());
        }
        message
    }
}

impl ApiMessage {
    pub fn files(&self) -> Vec<ApiFile> {
        let mut files = Vec::new();
        self.payload.collect_files(&mut files);
        files
    }
}

/// Gmail's base64, padded or not.
pub fn decode(data: &str) -> Option<Vec<u8>> {
    BASE64.decode(data).ok()
}

impl Message {
    fn read_part(&mut self, part: &Part) {
        if !part.filename.is_empty() {
            self.attachments.push(AttachmentPart {
                part_id: part.part_id.clone(),
                file_name: part.filename.clone(),
                mime_type: part.mime_type.clone(),
                size_bytes: part.body.size,
                is_inline: part
                    .header("Content-Disposition")
                    .is_some_and(|value| value.to_ascii_lowercase().starts_with("inline")),
            });
            return;
        }
        match part.mime_type.as_str() {
            "text/plain" => self.body_text.push_str(&part.text()),
            "text/html" => self
                .body_html
                .get_or_insert_default()
                .push_str(&part.text()),
            _ => {}
        }
        for inner in &part.parts {
            self.read_part(inner);
        }
    }
}

impl Part {
    fn collect_files(&self, files: &mut Vec<ApiFile>) {
        if !self.filename.is_empty() {
            files.push(ApiFile {
                file_name: self.filename.clone(),
                size_bytes: self.body.size,
                attachment_id: self.body.attachment_id.clone(),
                data: self.body.data.clone(),
            });
        }
        for inner in &self.parts {
            inner.collect_files(files);
        }
    }

    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|header| header.name.eq_ignore_ascii_case(name))
            .map(|header| header.value.as_str())
    }

    fn text(&self) -> String {
        let bytes = self
            .body
            .data
            .as_ref()
            .and_then(|data| decode(data))
            .unwrap_or_default();
        // Gmail often converts the text but leaves the original charset in the header
        String::from_utf8(bytes).unwrap_or_else(|error| {
            let charset = self.header("Content-Type").and_then(charset);
            let encoding = charset.unwrap_or(WINDOWS_1252);
            encoding.decode(error.as_bytes()).0.into_owned()
        })
    }
}

fn charset(content_type: &str) -> Option<&'static Encoding> {
    let parameters = mailparse::parse_content_type(content_type);
    Encoding::for_label(parameters.charset.as_bytes())
}

fn addresses(header: Option<&str>) -> Vec<Address> {
    let Some(header) = header else {
        return Vec::new();
    };
    let Ok(list) = addrparse(header) else {
        // better an odd sender than none
        return vec![Address {
            name: String::new(),
            address: header.trim().to_string(),
        }];
    };
    list.into_inner()
        .into_iter()
        .flat_map(|entry| match entry {
            MailAddr::Single(single) => vec![single],
            MailAddr::Group(group) => group.addrs,
        })
        .map(|single| Address {
            name: single.display_name.unwrap_or_default(),
            address: single.addr,
        })
        .collect()
}

fn html_to_text(html: &str) -> Option<String> {
    html2text::config::with_decorator(TrivialDecorator::new())
        .string_from_read(html.as_bytes(), TEXT_WIDTH)
        .ok()
}

/// Gmail escapes the snippet as HTML.
fn unescape(snippet: &str) -> String {
    html_to_text(snippet).map_or_else(|| snippet.to_string(), |text| text.trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    fn encode(text: impl AsRef<[u8]>) -> String {
        base64::engine::general_purpose::URL_SAFE.encode(text)
    }

    fn part(mime_type: &str, content_type: &str, body: impl AsRef<[u8]>) -> Value {
        json!({
            "partId": "0", "mimeType": mime_type, "filename": "",
            "headers": [{ "name": "Content-Type", "value": content_type }],
            "body": { "size": 1, "data": encode(body) },
        })
    }

    fn message(payload: Value) -> Message {
        let api: ApiMessage = serde_json::from_value(json!({
            "id": "m1", "threadId": "t1", "labelIds": ["INBOX"],
            "snippet": "Tom &amp; Ada&#39;s", "internalDate": "1700000000000",
            "sizeEstimate": 99, "payload": payload,
        }))
        .unwrap();
        api.into()
    }

    #[test]
    fn reads_headers_bodies_and_attachments() {
        let message = message(json!({
            "mimeType": "multipart/mixed",
            "headers": [
                { "name": "From", "value": "\"Rossi, Ada\" <ada@example.com>" },
                { "name": "to", "value": "Bob <bob@example.com>, team@example.com" },
                { "name": "Cc", "value": "eve@example.com" },
                { "name": "Subject", "value": "Perché no" },
                { "name": "Message-Id", "value": "<x@example.com>" },
            ],
            "parts": [
                { "mimeType": "multipart/alternative", "parts": [
                    part("text/plain", "text/plain; charset=UTF-8", "Ciao à tutti"),
                    part("text/html", "text/html", "<p>Ciao</p>"),
                ]},
                { "partId": "1", "mimeType": "application/pdf", "filename": "fattura.pdf",
                  "headers": [{ "name": "Content-Disposition", "value": "attachment" }],
                  "body": { "attachmentId": "changes", "size": 2048 } },
                { "partId": "2", "mimeType": "image/png", "filename": "logo.png",
                  "headers": [{ "name": "Content-Disposition", "value": "inline; filename=logo.png" }],
                  "body": { "attachmentId": "changes", "size": 10 } },
            ],
        }));

        assert_eq!(
            message.sender,
            Some(Address {
                name: "Rossi, Ada".into(),
                address: "ada@example.com".into()
            })
        );
        let recipients: Vec<_> = message
            .recipients
            .iter()
            .map(|(kind, to)| (*kind, to.address.as_str()))
            .collect();
        assert_eq!(
            recipients,
            [
                ("to", "bob@example.com"),
                ("to", "team@example.com"),
                ("cc", "eve@example.com")
            ]
        );
        assert_eq!(message.subject, "Perché no");
        assert_eq!(message.snippet, "Tom & Ada's");
        assert_eq!(message.rfc_message_id.as_deref(), Some("<x@example.com>"));
        assert_eq!(message.body_text, "Ciao à tutti");
        assert_eq!(message.body_html.as_deref(), Some("<p>Ciao</p>"));
        assert_eq!(message.sent_at, 1_700_000_000_000);
        let files: Vec<_> = message
            .attachments
            .iter()
            .map(|file| {
                (
                    file.part_id.as_str(),
                    file.file_name.as_str(),
                    file.size_bytes,
                    file.is_inline,
                )
            })
            .collect();
        assert_eq!(
            files,
            [
                ("1", "fattura.pdf", 2048, false),
                ("2", "logo.png", 10, true)
            ]
        );
    }

    #[test]
    fn takes_the_text_from_the_html_when_there_is_no_other() {
        let html = "<style>p{}</style><p>Fattura <a href='https://example.com'>numero 7</a></p>";
        let message = message(part("text/html", "text/html", html));
        assert_eq!(message.body_text.trim(), "Fattura numero 7");
    }

    #[test]
    fn decodes_texts_in_older_charsets() {
        let latin = message(part(
            "text/plain",
            "text/plain; charset=ISO-8859-1",
            b"perch\xe9",
        ));
        assert_eq!(latin.body_text, "perché");
        let unknown = message(part("text/plain", "text/plain", b"perch\xe9"));
        assert_eq!(unknown.body_text, "perché");
    }

    #[test]
    fn keeps_a_sender_that_is_not_a_valid_address() {
        let message = message(json!({
            "mimeType": "text/plain",
            "headers": [{ "name": "From", "value": "MAILER-DAEMON <" }],
        }));
        assert!(message.sender.unwrap().address.contains("MAILER-DAEMON"));
    }
}
