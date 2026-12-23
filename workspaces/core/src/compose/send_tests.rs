use std::{fs, path::PathBuf, sync::atomic::AtomicBool, time::Duration};

use mockito::{Matcher, Mock, Server, ServerGuard};
use serde_json::json;
use tempfile::TempDir;

use super::{send::send_at_pace, *};
use crate::{
    auth::{AuthError, google::GoogleEndpoints},
    gmail::{Pace, SyncError},
    messages::testing::mail,
    secrets::{SecretStore, testing::MemorySecrets},
    storage::Database,
};

const UPLOAD: &str = "/upload/gmail/v1/users/me/messages/send";

/// Ada's account, allowed to change mail, on a Gmail that answers what each test tells it to.
struct Fixture {
    dir: TempDir,
    database: Database,
    secrets: MemorySecrets,
    gmail: ServerGuard,
}

impl Fixture {
    fn new() -> Self {
        let (dir, database) = mail();
        database
            .connection()
            .execute_batch(
                "UPDATE main.accounts SET can_change_mail = 1;
                 UPDATE cache.messages SET rfc_message_id = '<m1@shop.example>' WHERE id = 1;",
            )
            .unwrap();
        let secrets = MemorySecrets::default();
        let credentials = json!({ "client": { "client_id": "c1" }, "refresh_token": "rt" });
        secrets.set("account-f1", &credentials.to_string()).unwrap();
        let mut gmail = Server::new();
        gmail
            .mock("POST", "/token")
            .with_header("content-type", "application/json")
            .with_body(
                json!({ "access_token": "at", "token_type": "Bearer", "expires_in": 3599 })
                    .to_string(),
            )
            .create();
        gmail
            .mock("GET", "/gmail/v1/users/me/settings/sendAs")
            .with_body(
                json!({ "sendAs": [
                    { "sendAsEmail": "alias@example.com", "displayName": "Alias" },
                    { "sendAsEmail": "ada@example.com", "displayName": "Ada Lovelace" },
                ]})
                .to_string(),
            )
            .create();
        Self {
            dir,
            database,
            secrets,
            gmail,
        }
    }

    fn outgoing(&self) -> PathBuf {
        self.dir.path().join("outgoing")
    }

    fn draft(
        &self,
        kind: Kind,
        original: Option<i64>,
        edit: impl FnOnce(&mut DraftContent),
    ) -> i64 {
        let mut content = start(&self.database, kind, original, 1).unwrap().content;
        edit(&mut content);
        save_draft(&self.database, None, 1, &content).unwrap().id
    }

    fn upload(&mut self, status: usize, body: Vec<Matcher>) -> Mock {
        self.gmail
            .mock("POST", UPLOAD)
            .match_query(Matcher::UrlEncoded("uploadType".into(), "multipart".into()))
            .match_body(Matcher::AllOf(body))
            .with_status(status)
            .with_body(json!({ "id": "sent1" }).to_string())
            .create()
    }

    fn send(&self, draft: i64, html: &str) -> Result<(), SendError> {
        let endpoints = GoogleEndpoints {
            authorize: String::new(),
            token: format!("{}/token", self.gmail.url()),
            gmail: self.gmail.url(),
        };
        let pace = Pace {
            per_unit: Duration::ZERO,
            first_retry: Duration::from_millis(1),
        };
        send_at_pace(
            &self.database,
            &self.secrets,
            &endpoints,
            &self.outgoing(),
            draft,
            html,
            &AtomicBool::new(false),
            pace,
        )
    }

    fn kept(&self, id: i64) -> bool {
        draft(&self.database, id).unwrap().is_some()
    }
}

fn has(text: &str) -> Matcher {
    Matcher::Regex(regex_escape(text))
}

fn regex_escape(text: &str) -> String {
    text.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == ' ' {
                c.to_string()
            } else {
                format!("\\x{{{:x}}}", c as u32)
            }
        })
        .collect()
}

#[test]
fn sends_a_reply_in_its_conversation_and_forgets_the_draft() {
    let mut fixture = Fixture::new();
    let source = fixture.dir.path().join("note.txt");
    fs::write(&source, "ciao").unwrap();
    let file = attach(&fixture.outgoing(), &source).unwrap();
    let id = fixture.draft(Kind::Reply, Some(1), |content| {
        content.bcc = vec!["boss@example.com".into()];
        content.files.push(file);
    });
    let upload = fixture.upload(
        200,
        vec![
            has(r#"{"threadId":"t1"}"#),
            has("From: \"Ada Lovelace\" <ada@example.com>"),
            has("To: \"Bob Verdi\" <bob@shop.example>"),
            has("Bcc: boss@example.com"),
            has("Subject: Re: Fattura"),
            has("In-Reply-To: <m1@shop.example>"),
            has("References: <m1@shop.example>"),
            has("<p>Grazie</p>"),
            has("filename=\"note.txt\""),
            has("\r\n\r\nciao\r\n"),
        ],
    );

    fixture.send(id, "<p>Grazie</p>").unwrap();

    upload.assert();
    assert!(!fixture.kept(id));
    assert_eq!(fs::read_dir(fixture.outgoing()).unwrap().count(), 0);
}

#[test]
fn forwards_the_files_of_the_original() {
    let mut fixture = Fixture::new();
    fixture
        .gmail
        .mock("GET", "/gmail/v1/users/me/messages/r1")
        .match_query(Matcher::Any)
        .with_body(
            json!({ "id": "r1", "payload": { "mimeType": "multipart/mixed", "parts": [
                { "partId": "1", "mimeType": "application/pdf", "filename": "a.pdf",
                  "body": { "attachmentId": "new-id", "size": 5 } },
            ]}})
            .to_string(),
        )
        .create();
    fixture
        .gmail
        .mock("GET", "/gmail/v1/users/me/messages/r1/attachments/new-id")
        .with_body(json!({ "size": 5, "data": "JVBERi0" }).to_string())
        .create();
    let id = fixture.draft(Kind::Forward, Some(1), |content| {
        content.to = vec!["carla@example.com".into()];
    });
    let upload = fixture.upload(
        200,
        vec![
            has("Subject: Fwd: Fattura"),
            has("filename=\"a.pdf\""),
            has("\r\n\r\n%PDF-\r\n"),
        ],
    );

    fixture.send(id, "<p>Ecco</p>").unwrap();

    upload.assert();
}

#[test]
fn refuses_what_gmail_would_refuse_before_calling_it() {
    let mut fixture = Fixture::new();
    let upload = fixture.upload(200, vec![]).expect(0);
    let nobody = fixture.draft(Kind::New, None, |_| {});
    let heavy = fixture.draft(Kind::New, None, |content| {
        content.to = vec!["bob@shop.example".into()];
        content.files.push(OutgoingFile {
            id: "1".into(),
            name: "film.mov".into(),
            size_bytes: MAX_BYTES,
        });
    });
    let odd = fixture.draft(Kind::New, None, |content| {
        content.to = vec!["not an address".into()];
    });

    assert!(matches!(
        fixture.send(nobody, ""),
        Err(SendError::NoRecipient)
    ));
    assert!(matches!(
        fixture.send(heavy, "<p>x</p>"),
        Err(SendError::TooLarge)
    ));
    assert!(matches!(
        fixture.send(odd, ""),
        Err(SendError::InvalidAddress(_))
    ));
    fixture
        .database
        .connection()
        .execute("UPDATE main.accounts SET can_change_mail = 0", [])
        .unwrap();
    let reply = fixture.draft(Kind::Reply, Some(1), |_| {});
    assert!(matches!(
        fixture.send(reply, ""),
        Err(SendError::Gmail(SyncError::Auth(
            AuthError::MissingPermission
        )))
    ));
    upload.assert();
    assert!(
        [nobody, heavy, odd, reply]
            .iter()
            .all(|id| fixture.kept(*id))
    );
}

#[test]
fn does_not_try_again_when_gmail_may_have_sent_it() {
    let mut fixture = Fixture::new();
    let upload = fixture.upload(500, vec![]).expect(1);
    let id = fixture.draft(Kind::Reply, Some(1), |_| {});

    assert!(fixture.send(id, "<p>x</p>").is_err());

    upload.assert();
    assert!(fixture.kept(id), "kept to send again");
}
