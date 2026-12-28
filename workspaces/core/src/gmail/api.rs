use std::{
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::{Duration, Instant},
};

use oauth2::reqwest::{Method, StatusCode, blocking::Client};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

use super::{SyncError, message::ApiMessage};
use crate::auth::{
    AuthError,
    google::{self, GoogleCredentials, GoogleEndpoints},
};

// Google allows 6,000 units a minute for each user; the rest is left to other uses of the project.
const UNITS_PER_MINUTE: u32 = 5_400;
const MAX_ATTEMPTS: u32 = 6;
const CANCEL_POLL: Duration = Duration::from_millis(50);

/// How fast to call Gmail.
#[derive(Debug, Clone, Copy)]
pub struct Pace {
    pub per_unit: Duration,
    /// The wait before the second attempt; it doubles at each one.
    pub first_retry: Duration,
}

impl Default for Pace {
    fn default() -> Self {
        Self {
            per_unit: Duration::from_secs(60) / UNITS_PER_MINUTE,
            first_retry: Duration::from_secs(2),
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Profile {
    history_id: String,
}

#[derive(Deserialize)]
pub struct Label {
    pub id: String,
    pub name: String,
    #[serde(rename = "type", default)]
    pub kind: String,
    pub color: Option<LabelColor>,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LabelColor {
    pub background_color: Option<String>,
    pub text_color: Option<String>,
}

#[derive(Deserialize)]
struct Labels {
    #[serde(default)]
    labels: Vec<Label>,
}

#[derive(Deserialize)]
pub struct MessageId {
    pub id: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MessagePage {
    #[serde(default)]
    messages: Vec<MessageId>,
    next_page_token: Option<String>,
}

#[derive(Deserialize)]
pub struct MessageChange {
    pub message: MessageId,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LabelChange {
    pub message: MessageId,
    #[serde(default)]
    pub label_ids: Vec<String>,
}

/// What happened in the mailbox, one step at a time and in order.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryRecord {
    #[serde(default)]
    pub messages_added: Vec<MessageChange>,
    #[serde(default)]
    pub messages_deleted: Vec<MessageChange>,
    #[serde(default)]
    pub labels_added: Vec<LabelChange>,
    #[serde(default)]
    pub labels_removed: Vec<LabelChange>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct HistoryPage {
    #[serde(default)]
    history: Vec<HistoryRecord>,
    next_page_token: Option<String>,
    history_id: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SendAs {
    send_as_email: String,
    #[serde(default)]
    display_name: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SendAsList {
    #[serde(default)]
    send_as: Vec<SendAs>,
}

#[derive(Deserialize)]
struct AttachmentBody {
    data: String,
}

struct Payload {
    content_type: String,
    bytes: Vec<u8>,
}

pub struct GmailClient<'a> {
    http: Client,
    endpoints: &'a GoogleEndpoints,
    credentials: GoogleCredentials,
    access_token: Option<(String, Instant)>,
    pace: Pace,
    next_call: Instant,
    cancelled: &'a AtomicBool,
}

impl<'a> GmailClient<'a> {
    pub fn new(
        endpoints: &'a GoogleEndpoints,
        credentials: GoogleCredentials,
        pace: Pace,
        cancelled: &'a AtomicBool,
    ) -> Result<Self, SyncError> {
        Ok(Self {
            http: google::http_client()?,
            endpoints,
            credentials,
            access_token: None,
            pace,
            next_call: Instant::now(),
            cancelled,
        })
    }

    pub fn history_id(&mut self) -> Result<String, SyncError> {
        Ok(self.get::<Profile>("profile", &[], 1)?.history_id)
    }

    pub fn labels(&mut self) -> Result<Vec<Label>, SyncError> {
        Ok(self.get::<Labels>("labels", &[], 1)?.labels)
    }

    /// The ids that match a Gmail search, newest first; spam and trash are left out.
    pub fn search(&mut self, query: &str) -> Result<Vec<String>, SyncError> {
        let mut ids = Vec::new();
        let mut page = String::new();
        loop {
            let found: MessagePage = self.get(
                "messages",
                &[("maxResults", "500"), ("q", query), ("pageToken", &page)],
                5,
            )?;
            ids.extend(found.messages.into_iter().map(|message| message.id));
            match found.next_page_token {
                Some(next) => page = next,
                None => return Ok(ids),
            }
        }
    }

    pub fn message(&mut self, id: &str) -> Result<ApiMessage, SyncError> {
        self.get(&format!("messages/{id}"), &[("format", "full")], 60)
    }

    pub fn message_labels(&mut self, id: &str) -> Result<Vec<String>, SyncError> {
        let message: ApiMessage =
            self.get(&format!("messages/{id}"), &[("format", "minimal")], 20)?;
        Ok(message.label_ids)
    }

    /// The changes since a history id and the id to ask from the next time. `NotFound` when Gmail
    /// has already forgotten that far back.
    pub fn history(&mut self, since: &str) -> Result<(Vec<HistoryRecord>, String), SyncError> {
        let mut records = Vec::new();
        let mut page = String::new();
        loop {
            let found: HistoryPage = self.get(
                "history",
                &[
                    ("startHistoryId", since),
                    ("maxResults", "500"),
                    ("pageToken", &page),
                ],
                2,
            )?;
            records.extend(found.history);
            match found.next_page_token {
                Some(next) => page = next,
                None => return Ok((records, found.history_id)),
            }
        }
    }

    /// Adds and removes labels on up to 1,000 messages at once.
    pub fn change_labels(
        &mut self,
        ids: &[String],
        add: &[&str],
        remove: &[&str],
    ) -> Result<(), SyncError> {
        let body = json!({ "ids": ids, "addLabelIds": add, "removeLabelIds": remove });
        self.call(Method::POST, "messages/batchModify", &[], Some(&body), 50)?;
        Ok(())
    }

    /// Makes a label shown in the list of labels and on the messages; returns its id.
    pub fn create_label(
        &mut self,
        name: &str,
        color: Option<&LabelColor>,
    ) -> Result<String, SyncError> {
        let body = json!({
            "name": name, "color": color,
            "labelListVisibility": "labelShow", "messageListVisibility": "show",
        });
        let answer = self.call(Method::POST, "labels", &[], Some(&body), 5)?;
        let label: MessageId = serde_json::from_str(&answer).map_err(google::network)?;
        Ok(label.id)
    }

    /// Renames a label, and changes its colour when given.
    pub fn update_label(
        &mut self,
        id: &str,
        name: &str,
        color: Option<&LabelColor>,
    ) -> Result<(), SyncError> {
        let body = match color {
            Some(color) => json!({ "name": name, "color": color }),
            None => json!({ "name": name }),
        };
        self.call(Method::PATCH, &format!("labels/{id}"), &[], Some(&body), 5)?;
        Ok(())
    }

    /// Gmail takes the label off every message.
    pub fn delete_label(&mut self, id: &str) -> Result<(), SyncError> {
        self.call(Method::DELETE, &format!("labels/{id}"), &[], None, 5)?;
        Ok(())
    }

    /// Moves a message to the trash, or takes it back out.
    pub fn trash(&mut self, id: &str, trashed: bool) -> Result<(), SyncError> {
        let action = if trashed { "trash" } else { "untrash" };
        // Google refuses a POST without a length
        let body = json!({});
        self.call(
            Method::POST,
            &format!("messages/{id}/{action}"),
            &[],
            Some(&body),
            5,
        )?;
        Ok(())
    }

    /// The name Gmail shows beside an address of the account, empty when none is set.
    pub fn display_name(&mut self, address: &str) -> Result<String, SyncError> {
        let list: SendAsList = self.get("settings/sendAs", &[], 1)?;
        Ok(list
            .send_as
            .into_iter()
            .find(|send_as| send_as.send_as_email.eq_ignore_ascii_case(address))
            .map(|send_as| send_as.display_name)
            .unwrap_or_default())
    }

    /// The content of an attachment, encoded as Gmail gives it.
    pub fn attachment(&mut self, message: &str, attachment: &str) -> Result<String, SyncError> {
        let path = format!("messages/{message}/attachments/{attachment}");
        Ok(self.get::<AttachmentBody>(&path, &[], 5)?.data)
    }

    /// Sends a whole message, in the conversation of `thread` when given. Never tried twice when
    /// Gmail may already have sent it.
    pub fn send(&mut self, raw: &[u8], thread: Option<&str>) -> Result<(), SyncError> {
        let boundary = boundary(raw);
        let metadata = json!({ "threadId": thread });
        let mut bytes = format!(
            "--{boundary}\r\ncontent-type: application/json; charset=UTF-8\r\n\r\n{metadata}\r\n\
             --{boundary}\r\ncontent-type: message/rfc822\r\n\r\n"
        )
        .into_bytes();
        bytes.extend_from_slice(raw);
        bytes.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
        let payload = Payload {
            content_type: format!("multipart/related; boundary={boundary}"),
            bytes,
        };
        let url = format!(
            "{}/upload/gmail/v1/users/me/messages/send",
            self.endpoints.gmail
        );
        let query = [("uploadType", "multipart")];
        self.request(Method::POST, &url, &query, Some(&payload), 100, false)?;
        Ok(())
    }

    fn get<T: DeserializeOwned>(
        &mut self,
        path: &str,
        query: &[(&str, &str)],
        units: u32,
    ) -> Result<T, SyncError> {
        let body = self.call(Method::GET, path, query, None, units)?;
        serde_json::from_str(&body).map_err(|error| google::network(error).into())
    }

    fn call(
        &mut self,
        method: Method,
        path: &str,
        query: &[(&str, &str)],
        body: Option<&Value>,
        units: u32,
    ) -> Result<String, SyncError> {
        let body = body.map(|value| Payload {
            content_type: "application/json".into(),
            bytes: value.to_string().into_bytes(),
        });
        let url = format!("{}/gmail/v1/users/me/{path}", self.endpoints.gmail);
        self.request(method, &url, query, body.as_ref(), units, true)
    }

    /// The body of the answer. Without `retry_unsure`, an answer that leaves unknown whether Gmail
    /// did it, such as a server error, is not tried again.
    fn request(
        &mut self,
        method: Method,
        url: &str,
        query: &[(&str, &str)],
        body: Option<&Payload>,
        units: u32,
        retry_unsure: bool,
    ) -> Result<String, SyncError> {
        let query: Vec<_> = query
            .iter()
            .filter(|(_, value)| !value.is_empty())
            .collect();
        let mut renewed = false;
        let mut attempt = 0;
        loop {
            let token = self.access_token()?;
            self.wait_until(self.next_call)?;
            self.next_call = Instant::now() + self.pace.per_unit * units;
            let mut request = self
                .http
                .request(method.clone(), url)
                .query(&query)
                .bearer_auth(token);
            if let Some(body) = body {
                request = request
                    .header("content-type", body.content_type.as_str())
                    .body(body.bytes.clone());
            }
            let answer = request
                .send()
                .and_then(|response| Ok((response.status(), response.text()?)));
            attempt += 1;
            let error = match answer {
                Ok((status, body)) if status.is_success() => return Ok(body),
                Ok((status, _)) if status.is_server_error() && !retry_unsure => {
                    return Err(AuthError::Network(format!("Gmail answered {status}")).into());
                }
                Err(error) if !retry_unsure && !error.is_connect() => {
                    return Err(google::network(error).into());
                }
                Ok((StatusCode::NOT_FOUND, _)) => return Err(SyncError::NotFound),
                Ok((StatusCode::CONFLICT, _)) => return Err(SyncError::Conflict),
                Ok((StatusCode::UNAUTHORIZED, _)) if !renewed => {
                    renewed = true;
                    self.access_token = None;
                    continue;
                }
                Ok((StatusCode::UNAUTHORIZED, _)) => return Err(AuthError::Expired.into()),
                Ok((status, body)) if google::is_api_disabled(status, &body) => {
                    return Err(AuthError::ApiDisabled.into());
                }
                Ok((StatusCode::FORBIDDEN, body)) if lacks_permission(&body) => {
                    return Err(AuthError::MissingPermission.into());
                }
                Ok((status, body)) if is_rate_limit(status, &body) => SyncError::RateLimited,
                Ok((status, _)) if status.is_server_error() => {
                    AuthError::Network(format!("Gmail answered {status}")).into()
                }
                Ok((status, _)) => {
                    return Err(AuthError::Rejected(format!("Gmail answered {status}")).into());
                }
                Err(error) => google::network(error).into(),
            };
            if attempt == MAX_ATTEMPTS {
                return Err(error);
            }
            self.wait_until(Instant::now() + self.pace.first_retry * 2_u32.pow(attempt - 1))?;
        }
    }

    fn access_token(&mut self) -> Result<String, SyncError> {
        if let Some((token, expires)) = &self.access_token
            && Instant::now() < *expires
        {
            return Ok(token.clone());
        }
        let (token, lasts) = google::refresh(&self.http, self.endpoints, &self.credentials)?;
        let margin = Duration::from_secs(60);
        self.access_token = Some((token.clone(), Instant::now() + lasts.saturating_sub(margin)));
        Ok(token)
    }

    fn wait_until(&self, moment: Instant) -> Result<(), SyncError> {
        loop {
            if self.cancelled.load(Ordering::Relaxed) {
                return Err(AuthError::Cancelled.into());
            }
            let left = moment.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Ok(());
            }
            thread::sleep(left.min(CANCEL_POLL));
        }
    }
}

/// A boundary the message does not hold.
fn boundary(raw: &[u8]) -> String {
    (0_u32..)
        .map(|n| format!("email-enhancer-{n}-{}", raw.len()))
        .find(|candidate| {
            !raw.windows(candidate.len())
                .any(|window| window == candidate.as_bytes())
        })
        .unwrap_or_default()
}

/// The access was given for less than what was asked, such as reading only.
fn lacks_permission(body: &str) -> bool {
    ["insufficientPermissions", "ACCESS_TOKEN_SCOPE_INSUFFICIENT"]
        .iter()
        .any(|reason| body.contains(reason))
}

fn is_rate_limit(status: StatusCode, body: &str) -> bool {
    status == StatusCode::TOO_MANY_REQUESTS
        || (status == StatusCode::FORBIDDEN
            && [
                "rateLimitExceeded",
                "userRateLimitExceeded",
                "RATE_LIMIT_EXCEEDED",
            ]
            .iter()
            .any(|reason| body.contains(reason)))
}
