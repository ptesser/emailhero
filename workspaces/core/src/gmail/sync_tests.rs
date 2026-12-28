use std::{sync::atomic::Ordering, time::Duration};

use mockito::{Matcher, Mock, Server, ServerGuard};
use serde_json::{Value, json};
use tempfile::TempDir;

use super::*;
use crate::{
    accounts::connect_google,
    auth::google::{Authorization, GoogleClient, GoogleCredentials},
    gmail::{
        Accounts, LabelColor, LabelError, Mark, Marked, SyncStatus, Trashed, attachments,
        create_label, delete_label, edit_label, mark, mark_conversation_read, mark_conversations,
        palette, status, tag_to_label, trash_conversation, trash_message, untrash,
    },
    secrets::testing::MemorySecrets,
};

/// An account on a Gmail that answers what each test tells it to.
struct Fixture {
    _dir: TempDir,
    database: Database,
    secrets: MemorySecrets,
    account: i64,
    gmail: ServerGuard,
    cancelled: AtomicBool,
}

impl Fixture {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let database = Database::open_in(&dir);
        let secrets = MemorySecrets::default();
        let authorization = Authorization {
            email: "ada@example.com".into(),
            credentials: GoogleCredentials {
                client: GoogleClient {
                    client_id: "c1".into(),
                    client_secret: None,
                },
                refresh_token: "rt".into(),
            },
        };
        let account = connect_google(&database, &secrets, &authorization).unwrap();
        let mut fixture = Self {
            _dir: dir,
            database,
            secrets,
            account: account.id,
            gmail: Server::new(),
            cancelled: AtomicBool::new(false),
        };
        fixture.token(
            200,
            json!({ "access_token": "at", "token_type": "Bearer", "expires_in": 3599 }),
        );
        fixture.answer("profile", &[], json!({ "historyId": "10" }));
        fixture.answer(
            "labels",
            &[],
            json!({ "labels": [
                { "id": "INBOX", "name": "INBOX", "type": "system" },
                { "id": "Label_7", "name": "Clienti", "type": "user",
                  "color": { "backgroundColor": "#16a765", "textColor": "#ffffff" } },
            ]}),
        );
        fixture
    }

    fn token(&mut self, status: usize, body: Value) {
        self.gmail
            .mock("POST", "/token")
            .with_status(status)
            .with_header("content-type", "application/json")
            .with_body(body.to_string())
            .create();
    }

    fn mock(&mut self, path: &str, query: &[(&str, &str)], status: usize, body: &Value) -> Mock {
        let query = query
            .iter()
            .map(|(name, value)| Matcher::UrlEncoded((*name).into(), (*value).into()))
            .collect();
        self.gmail
            .mock("GET", format!("/gmail/v1/users/me/{path}").as_str())
            .match_query(Matcher::AllOf(query))
            .with_status(status)
            .with_body(body.to_string())
            .expect_at_least(0)
            .create()
    }

    fn answer(&mut self, path: &str, query: &[(&str, &str)], body: Value) {
        self.mock(path, query, 200, &body);
    }

    fn mailbox(&mut self, ids: &[&str]) {
        let messages: Vec<_> = ids.iter().map(|id| json!({ "id": id })).collect();
        self.answer("messages", &[], json!({ "messages": messages }));
        for id in ids {
            self.message(id, &["INBOX"]);
        }
    }

    fn message(&mut self, id: &str, labels: &[&str]) {
        let body = json!({
            "id": id, "threadId": "t1", "labelIds": labels,
            "internalDate": accounts::now().to_string(),
            "payload": {
                "mimeType": "multipart/mixed",
                "headers": [{ "name": "Subject", "value": format!("Subject {id}") }],
                "parts": [{ "partId": "1", "mimeType": "application/pdf", "filename": "a.pdf",
                            "body": { "attachmentId": "x", "size": 5 } }],
            },
        });
        self.answer(&format!("messages/{id}"), &[], body);
    }

    fn history(&mut self, since: &str, next: &str, records: Value) {
        let body = json!({ "historyId": next, "history": records });
        self.answer("history", &[("startHistoryId", since)], body);
    }

    fn sync(&mut self) -> Result<(), SyncError> {
        let endpoints = GoogleEndpoints {
            authorize: String::new(),
            token: format!("{}/token", self.gmail.url()),
            gmail: self.gmail.url(),
        };
        let pace = Pace {
            per_unit: Duration::ZERO,
            first_retry: Duration::from_millis(1),
        };
        sync_at_pace(
            &mut self.database,
            &self.secrets,
            &endpoints,
            self.account,
            &self.cancelled,
            pace,
        )
    }

    fn status(&self) -> SyncStatus {
        status(&self.database, self.account).unwrap()
    }

    fn column(&self, query: &str) -> Vec<String> {
        self.database
            .connection()
            .prepare(query)
            .unwrap()
            .query_map([], |row| row.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    }

    fn stored(&self) -> Vec<String> {
        self.column("SELECT remote_message_id FROM cache.messages ORDER BY remote_message_id")
    }

    fn labels_of(&self, id: &str) -> Vec<String> {
        self.column(&format!(
            "SELECT remote_label_id FROM cache.message_labels l
             JOIN cache.messages m ON m.id = l.message_id
             WHERE m.remote_message_id = '{id}' ORDER BY remote_label_id"
        ))
    }
}

#[test]
fn downloads_the_last_year_the_first_time() {
    let mut fixture = Fixture::new();
    fixture.history("10", "10", json!([]));
    fixture.message("m1", &["INBOX"]);
    fixture.message("m2", &["INBOX"]);
    let since = (accounts::now() - YEAR) / 1000;
    // a few seconds, should the clock move during the test
    let query = Matcher::Regex(format!("q=after%3A({since}|{}|{})", since + 1, since + 2));
    for (page, body) in [
        (
            "",
            json!({ "messages": [{ "id": "m1" }], "nextPageToken": "p2" }),
        ),
        ("pageToken=p2", json!({ "messages": [{ "id": "m2" }] })),
    ] {
        fixture
            .gmail
            .mock("GET", "/gmail/v1/users/me/messages")
            .match_query(Matcher::AllOf(vec![
                query.clone(),
                Matcher::Regex(page.into()),
            ]))
            .with_body(body.to_string())
            .create();
    }

    fixture.sync().unwrap();

    assert_eq!(fixture.stored(), ["m1", "m2"]);
    let status = fixture.status();
    assert_eq!((status.messages, status.pending), (2, 0));
    assert!(status.last_synced_at.is_some());
    assert_eq!(status.since.unwrap() / 1000 / 10, since / 10);
    assert_eq!(
        fixture.column(
            "SELECT name || ' ' || background_color || ' ' || text_color
             FROM cache.labels WHERE is_system = 0"
        ),
        ["Clienti #16a765 #ffffff"]
    );
}

#[test]
fn links_each_attachment_to_its_message_in_gmail() {
    let mut fixture = Fixture::new();
    fixture.history("10", "10", json!([]));
    fixture.mailbox(&["m1"]);
    fixture.sync().unwrap();

    let files = attachments(&fixture.database, 1).unwrap();

    assert_eq!(files[0].file_name, "a.pdf");
    assert_eq!(files[0].size_bytes, Some(5));
    assert_eq!(
        files[0].url,
        "https://mail.google.com/mail/?authuser=ada%40example.com#all/m1"
    );
}

#[test]
fn follows_what_changes_in_the_mailbox() {
    let mut fixture = Fixture::new();
    fixture.mailbox(&["m1", "m2", "m3"]);
    fixture.history(
        "10",
        "20",
        json!([
            { "messagesAdded": [{ "message": { "id": "m4" } }] },
            { "labelsAdded": [{ "message": { "id": "m1" }, "labelIds": ["Label_7"] }] },
            { "labelsRemoved": [{ "message": { "id": "m1" }, "labelIds": ["INBOX"] }] },
            { "messagesDeleted": [{ "message": { "id": "m2" } }] },
            { "labelsAdded": [{ "message": { "id": "m3" }, "labelIds": ["TRASH"] }] },
        ]),
    );
    fixture.message("m4", &["INBOX"]);
    fixture.history(
        "20",
        "30",
        json!([
            { "labelsRemoved": [{ "message": { "id": "m3" }, "labelIds": ["TRASH"] }] },
        ]),
    );

    fixture.sync().unwrap();
    // the first sync only lists: the changes since then arrive with the second
    assert_eq!(fixture.stored(), ["m1", "m2", "m3"]);

    fixture.sync().unwrap();
    assert_eq!(fixture.stored(), ["m1", "m4"]);
    assert_eq!(fixture.labels_of("m1"), ["Label_7"]);

    fixture.sync().unwrap();
    assert_eq!(fixture.stored(), ["m1", "m3", "m4"], "back from the trash");
}

#[test]
fn compares_everything_when_gmail_forgot_the_history() {
    let mut fixture = Fixture::new();
    fixture.mailbox(&["m1", "m2"]);
    fixture.sync().unwrap();

    fixture.gmail.reset();
    fixture.token(200, json!({ "access_token": "at", "token_type": "Bearer" }));
    fixture.answer("labels", &[], json!({}));
    fixture.answer("profile", &[], json!({ "historyId": "90" }));
    fixture.mock("history", &[("startHistoryId", "10")], 404, &json!({}));
    let messages = json!({ "messages": [{ "id": "m3" }, { "id": "m2" }] });
    fixture.answer("messages", &[], messages);
    fixture.message("m3", &["INBOX"]);
    let labels = json!({ "id": "m2", "labelIds": ["Label_7"] });
    fixture.answer("messages/m2", &[("format", "minimal")], labels);

    fixture.sync().unwrap();

    assert_eq!(fixture.stored(), ["m2", "m3"]);
    assert_eq!(fixture.labels_of("m2"), ["Label_7"]);
}

#[test]
fn goes_on_from_where_it_stopped() {
    let mut fixture = Fixture::new();
    fixture.history("10", "10", json!([]));
    fixture.answer(
        "messages",
        &[],
        json!({ "messages": [{ "id": "m1" }, { "id": "m2" }] }),
    );
    fixture.message("m1", &["INBOX"]);
    let refused = fixture.mock("messages/m2", &[], 400, &json!({}));

    assert!(matches!(
        fixture.sync(),
        Err(SyncError::Auth(AuthError::Rejected(_)))
    ));
    let status = fixture.status();
    assert_eq!((status.messages, status.pending), (1, 1));
    assert_eq!(status.last_synced_at, None);

    refused.remove();
    fixture.message("m2", &["INBOX"]);
    fixture.sync().unwrap();
    assert_eq!(fixture.stored(), ["m1", "m2"]);
}

#[test]
fn downloads_older_mail_when_the_user_extends_the_period() {
    let mut fixture = Fixture::new();
    fixture.history("10", "10", json!([]));
    fixture.mailbox(&["m1"]);
    fixture.sync().unwrap();
    let first = fixture.status().since.unwrap();

    extend(&fixture.database, fixture.account, Extension::OneYear).unwrap();
    assert_eq!(fixture.status().since, Some(first - YEAR));

    extend(&fixture.database, fixture.account, Extension::Everything).unwrap();
    assert_eq!(fixture.status().since, Some(0));
    let query = format!("before:{}", first / 1000 + 1);
    let messages = json!({ "messages": [{ "id": "m1" }, { "id": "m0" }] });
    fixture.gmail.reset();
    fixture.token(200, json!({ "access_token": "at", "token_type": "Bearer" }));
    fixture.answer("labels", &[], json!({}));
    fixture.history("10", "10", json!([]));
    fixture.answer("messages", &[("q", &query)], messages);
    fixture.message("m0", &["INBOX"]);

    fixture.sync().unwrap();
    assert_eq!(fixture.stored(), ["m0", "m1"]);
    // listed once: the same call again would find no mock for another query
    fixture.sync().unwrap();
}

#[test]
fn leaves_out_spam_and_messages_deleted_meanwhile() {
    let mut fixture = Fixture::new();
    let messages = json!({ "messages": [{ "id": "spam" }, { "id": "gone" }, { "id": "m1" }] });
    fixture.answer("messages", &[], messages);
    fixture.message("spam", &["SPAM"]);
    fixture.mock("messages/gone", &[], 404, &json!({}));
    fixture.message("m1", &["INBOX"]);

    fixture.sync().unwrap();

    assert_eq!(fixture.stored(), ["m1"]);
    assert_eq!(fixture.status().pending, 0);
}

#[test]
fn slows_down_and_tries_again() {
    let mut fixture = Fixture::new();
    let limit = json!({ "error": { "errors": [{ "reason": "userRateLimitExceeded" }] } });
    fixture.gmail.reset();
    fixture.token(200, json!({ "access_token": "at", "token_type": "Bearer" }));
    fixture.answer("labels", &[], json!({}));
    let limited = fixture
        .gmail
        .mock("GET", "/gmail/v1/users/me/profile")
        .with_status(403)
        .with_body(limit.to_string())
        .expect(MAX_TRIES)
        .create();

    assert!(matches!(fixture.sync(), Err(SyncError::RateLimited)));

    limited.assert();
}

const MAX_TRIES: usize = 6;

#[test]
fn asks_to_connect_again_when_the_access_is_over() {
    let mut fixture = Fixture::new();
    fixture.gmail.reset();
    fixture.token(400, json!({ "error": "invalid_grant" }));
    assert!(matches!(
        fixture.sync(),
        Err(SyncError::Auth(AuthError::Expired))
    ));
}

#[test]
fn stops_when_cancelled() {
    let mut fixture = Fixture::new();
    fixture.cancelled.store(true, Ordering::Relaxed);
    assert!(matches!(
        fixture.sync(),
        Err(SyncError::Auth(AuthError::Cancelled))
    ));
}

impl Fixture {
    fn id_of(&self, remote_id: &str) -> i64 {
        self.database
            .connection()
            .query_row(
                "SELECT id FROM cache.messages WHERE remote_message_id = ?1",
                [remote_id],
                |row| row.get(0),
            )
            .unwrap()
    }

    fn changes_left(&self) -> Vec<String> {
        self.column("SELECT remote_message_id || ' ' || added FROM cache.label_changes")
    }

    fn change_labels(&mut self, status: usize, body: &Value, response: Value) -> Mock {
        self.gmail
            .mock("POST", "/gmail/v1/users/me/messages/batchModify")
            .match_body(Matcher::Json(body.clone()))
            .with_status(status)
            .with_body(response.to_string())
            .create()
    }
}

#[test]
fn marks_the_mail_read_here_at_once_and_on_gmail_at_the_sync() {
    let mut fixture = Fixture::new();
    fixture.mailbox(&["m1", "m2"]);
    fixture.message("m1", &["INBOX", "UNREAD"]);
    fixture.history("10", "10", json!([]));
    fixture.sync().unwrap();
    let (m1, m2) = (fixture.id_of("m1"), fixture.id_of("m2"));

    let account = fixture.account;
    assert_eq!(
        mark(&mut fixture.database, m1, false).unwrap(),
        Some(account)
    );
    mark(&mut fixture.database, m2, true).unwrap();
    assert_eq!(fixture.labels_of("m1"), ["INBOX"]);
    assert_eq!(fixture.labels_of("m2"), ["INBOX", "UNREAD"]);
    assert_eq!(mark(&mut fixture.database, 999, false).unwrap(), None);

    let read = json!({ "ids": ["m1"], "addLabelIds": [], "removeLabelIds": ["UNREAD"] });
    let unread = json!({ "ids": ["m2"], "addLabelIds": ["UNREAD"], "removeLabelIds": [] });
    let sent = [
        fixture.change_labels(204, &read, json!("")),
        fixture.change_labels(204, &unread, json!("")),
    ];
    fixture.sync().unwrap();

    sent.iter().for_each(Mock::assert);
    assert!(fixture.changes_left().is_empty());
}

#[test]
fn keeps_the_changes_for_later_when_the_access_reads_only() {
    let mut fixture = Fixture::new();
    fixture.mailbox(&["m1"]);
    fixture.history("10", "10", json!([]));
    fixture.sync().unwrap();
    let m1 = fixture.id_of("m1");
    mark(&mut fixture.database, m1, true).unwrap();
    let refused = json!({ "error": { "status": "PERMISSION_DENIED",
        "details": [{ "reason": "ACCESS_TOKEN_SCOPE_INSUFFICIENT" }] } });
    let body = json!({ "ids": ["m1"], "addLabelIds": ["UNREAD"], "removeLabelIds": [] });
    let refusal = fixture.change_labels(403, &body, refused);

    fixture.sync().unwrap();

    refusal.assert();
    assert_eq!(fixture.changes_left(), ["m1 1"]);
    assert_eq!(
        fixture.labels_of("m1"),
        ["INBOX", "UNREAD"],
        "Gmail's labels do not win"
    );
    let can: bool = fixture
        .database
        .connection()
        .query_row("SELECT can_change_mail FROM main.accounts", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert!(!can);
    fixture.sync().unwrap();
    refusal.assert();
}

#[test]
fn tells_the_reader_whether_gmail_has_the_change_yet() {
    let mut fixture = Fixture::new();
    fixture.mailbox(&["m1"]);
    fixture.history("10", "10", json!([]));
    fixture.sync().unwrap();
    let m1 = fixture.id_of("m1");
    let read = |database: &Database| crate::messages::read(database, m1).unwrap().unwrap();
    let before = read(&fixture.database);
    assert!(before.can_change_mail && !before.change_pending);

    mark(&mut fixture.database, m1, false).unwrap();

    let after = read(&fixture.database);
    assert!(after.change_pending && !after.summary.unread);
}

impl Fixture {
    /// Gmail as after the first sync, with no answer about history yet.
    fn later(&mut self) {
        self.gmail.reset();
        self.token(200, json!({ "access_token": "at", "token_type": "Bearer" }));
        self.answer("labels", &[], json!({}));
    }
}

#[test]
fn lets_gmail_win_when_the_user_changed_the_message_there_afterwards() {
    let mut fixture = Fixture::new();
    fixture.mailbox(&["m1"]);
    fixture.message("m1", &["INBOX", "UNREAD"]);
    fixture.history("10", "10", json!([]));
    fixture.sync().unwrap();
    let m1 = fixture.id_of("m1");
    mark(&mut fixture.database, m1, false).unwrap();

    fixture.later();
    fixture.history(
        "10",
        "20",
        json!([{ "labelsAdded": [{ "message": { "id": "m1" }, "labelIds": ["UNREAD"] }] }]),
    );
    fixture.history("20", "20", json!([]));
    let read = json!({ "ids": ["m1"], "addLabelIds": [], "removeLabelIds": ["UNREAD"] });
    let never = fixture.change_labels(204, &read, json!("")).expect(0);
    fixture.sync().unwrap();

    never.assert();
    assert!(fixture.changes_left().is_empty());
    assert_eq!(fixture.labels_of("m1"), ["INBOX", "UNREAD"]);
}

#[test]
fn does_not_take_its_own_change_for_one_made_on_gmail() {
    let mut fixture = Fixture::new();
    fixture.mailbox(&["m1"]);
    fixture.message("m1", &["INBOX", "UNREAD"]);
    fixture.history("10", "10", json!([]));
    fixture.sync().unwrap();
    let m1 = fixture.id_of("m1");
    mark(&mut fixture.database, m1, false).unwrap();
    fixture.later();
    fixture.history("10", "20", json!([]));
    fixture.history("20", "20", json!([]));
    let read = json!({ "ids": ["m1"], "addLabelIds": [], "removeLabelIds": ["UNREAD"] });
    fixture.change_labels(204, &read, json!(""));
    fixture.sync().unwrap();

    mark(&mut fixture.database, m1, true).unwrap();
    fixture.later();
    fixture.history(
        "20",
        "30",
        json!([{ "labelsRemoved": [{ "message": { "id": "m1" }, "labelIds": ["UNREAD"] }] }]),
    );
    fixture.history("30", "30", json!([]));
    let unread = json!({ "ids": ["m1"], "addLabelIds": ["UNREAD"], "removeLabelIds": [] });
    let sent = fixture.change_labels(204, &unread, json!(""));
    fixture.sync().unwrap();

    sent.assert();
    assert!(fixture.changes_left().is_empty());
    assert_eq!(fixture.labels_of("m1"), ["INBOX", "UNREAD"]);
}

#[test]
fn marks_the_whole_conversation_read() {
    let mut fixture = Fixture::new();
    fixture.mailbox(&["m1", "m2"]);
    fixture.message("m1", &["INBOX", "UNREAD"]);
    fixture.message("m2", &["INBOX", "UNREAD"]);
    fixture.history("10", "10", json!([]));
    fixture.sync().unwrap();
    let m2 = fixture.id_of("m2");
    let account = fixture.account;

    assert_eq!(
        mark_conversation_read(&mut fixture.database, m2).unwrap(),
        Some(account)
    );

    assert_eq!(fixture.labels_of("m1"), ["INBOX"]);
    assert_eq!(fixture.labels_of("m2"), ["INBOX"]);
    assert_eq!(fixture.changes_left(), ["m1 0", "m2 0"]);
    assert_eq!(
        mark_conversation_read(&mut fixture.database, m2).unwrap(),
        None
    );
}

impl Fixture {
    fn trash_left(&self) -> Vec<String> {
        self.column(
            "SELECT remote_message_id || ' ' || trashed || ' ' || sent FROM cache.trash_changes
             ORDER BY remote_message_id",
        )
    }

    fn trash_call(&mut self, id: &str, action: &str, status: usize) -> Mock {
        self.gmail
            .mock(
                "POST",
                format!("/gmail/v1/users/me/messages/{id}/{action}").as_str(),
            )
            .with_status(status)
            .with_body("{}")
            .create()
    }

    fn shown(&self, id: &str) -> bool {
        crate::messages::read(&self.database, self.id_of(id))
            .unwrap()
            .is_some()
    }

    /// Two messages of one conversation, downloaded.
    fn conversation(&mut self) {
        self.mailbox(&["m1", "m2"]);
        self.history("10", "10", json!([]));
        self.sync().unwrap();
    }
}

#[test]
fn trashes_a_message_here_at_once_and_on_gmail_at_the_sync() {
    let mut fixture = Fixture::new();
    fixture.conversation();
    let m1 = fixture.id_of("m1");

    let (account, trashed) = trash_message(&mut fixture.database, m1).unwrap().unwrap();

    assert_eq!(account, fixture.account);
    assert_eq!(trashed.messages, ["m1"]);
    assert!(!fixture.shown("m1"));
    assert!(fixture.shown("m2"));
    assert_eq!(
        trash_message(&mut fixture.database, m1).unwrap(),
        None,
        "already hidden"
    );
    let sent = fixture.trash_call("m1", "trash", 200);
    fixture.sync().unwrap();
    sent.assert();
    assert_eq!(
        fixture.trash_left(),
        ["m1 1 1"],
        "hidden until the history drops it"
    );

    fixture.later();
    fixture.history(
        "10",
        "20",
        json!([{ "labelsAdded": [{ "message": { "id": "m1" }, "labelIds": ["TRASH"] }] }]),
    );
    fixture.history("20", "20", json!([]));
    fixture.sync().unwrap();
    assert_eq!(fixture.stored(), ["m2"]);
    assert!(fixture.trash_left().is_empty());
}

#[test]
fn trashes_the_whole_conversation() {
    let mut fixture = Fixture::new();
    fixture.mailbox(&["m1", "m2"]);
    fixture.message("m1", &["INBOX", "Label_7"]);
    fixture.message("m2", &["INBOX", "Label_7"]);
    fixture.history("10", "10", json!([]));
    fixture.sync().unwrap();
    let m2 = fixture.id_of("m2");
    let clienti = |database: &Database| crate::messages::labels(database).unwrap()[0].messages;
    assert_eq!(clienti(&fixture.database), 2);

    let (_, trashed) = trash_conversation(&mut fixture.database, m2)
        .unwrap()
        .unwrap();

    let mut messages = trashed.messages;
    messages.sort();
    assert_eq!(messages, ["m1", "m2"]);
    assert!(!fixture.shown("m1") && !fixture.shown("m2"));
    assert_eq!(clienti(&fixture.database), 0);
}

#[test]
fn takes_back_what_gmail_has_not_heard_of_yet_by_forgetting_it() {
    let mut fixture = Fixture::new();
    fixture.conversation();
    let m1 = fixture.id_of("m1");
    let (_, trashed) = trash_message(&mut fixture.database, m1).unwrap().unwrap();

    let account = untrash(&mut fixture.database, &trashed).unwrap();

    assert_eq!(account, Some(fixture.account));
    assert!(fixture.shown("m1"));
    assert!(fixture.trash_left().is_empty());
    let never = fixture.trash_call("m1", "trash", 200).expect(0);
    fixture.sync().unwrap();
    never.assert();
}

#[test]
fn takes_out_of_gmail_trash_what_was_sent_there() {
    let mut fixture = Fixture::new();
    fixture.conversation();
    let m1 = fixture.id_of("m1");
    let (_, trashed) = trash_message(&mut fixture.database, m1).unwrap().unwrap();
    fixture.trash_call("m1", "trash", 200);
    fixture.sync().unwrap();

    untrash(&mut fixture.database, &trashed).unwrap();

    assert!(fixture.shown("m1"));
    assert_eq!(fixture.trash_left(), ["m1 0 0"]);
    let sent = fixture.trash_call("m1", "untrash", 200);
    fixture.sync().unwrap();
    sent.assert();
    assert!(fixture.trash_left().is_empty());
}

#[test]
fn forgets_a_trashed_message_gmail_no_longer_has() {
    let mut fixture = Fixture::new();
    fixture.conversation();
    let m1 = fixture.id_of("m1");
    trash_message(&mut fixture.database, m1).unwrap();
    fixture.trash_call("m1", "trash", 404);

    fixture.sync().unwrap();

    assert_eq!(fixture.stored(), ["m2"]);
    assert!(fixture.trash_left().is_empty());
}

#[test]
fn does_not_take_back_what_belongs_to_an_account_no_longer_here() {
    let mut fixture = Fixture::new();
    let gone = Trashed {
        account: 999,
        messages: vec!["m1".into()],
    };
    assert_eq!(untrash(&mut fixture.database, &gone).unwrap(), None);
}

impl Fixture {
    fn user_labels(&self) -> Vec<String> {
        self.column(
            "SELECT name || ' ' || coalesce(change, '-') FROM cache.labels
             WHERE NOT is_system ORDER BY name",
        )
    }

    fn label_call(&mut self, method: &str, path: &str, body: Value, answer: Value) -> Mock {
        self.gmail
            .mock(method, format!("/gmail/v1/users/me/{path}").as_str())
            .match_body(Matcher::PartialJson(body))
            .with_status(200)
            .with_body(answer.to_string())
            .create()
    }

    /// Gmail after the first sync, with these labels besides the system ones.
    fn later_with(&mut self, labels: Value) {
        self.gmail.reset();
        self.token(200, json!({ "access_token": "at", "token_type": "Bearer" }));
        let mut all = vec![json!({ "id": "INBOX", "name": "INBOX", "type": "system" })];
        all.extend(labels.as_array().unwrap().iter().cloned());
        self.answer("labels", &[], json!({ "labels": all }));
        self.history("10", "10", json!([]));
    }

    fn mark(&mut self, id: &str, mark: Mark, added: bool) -> Marked {
        let id = self.id_of(id);
        mark_conversations(&mut self.database, &[id], &mark, added).unwrap()
    }
}

fn clienti() -> Value {
    json!({ "id": "Label_7", "name": "Clienti", "type": "user" })
}

#[test]
fn puts_a_label_on_the_whole_conversation_here_at_once_and_on_gmail_at_the_sync() {
    let mut fixture = Fixture::new();
    fixture.conversation();
    let (m1, account) = (fixture.id_of("m1"), fixture.account);

    let marked = fixture.mark("m1", Mark::Label("clienti".into()), true);

    assert_eq!(
        marked,
        Marked {
            accounts: vec![account],
            changed: vec![m1]
        }
    );
    assert_eq!(fixture.labels_of("m2"), ["INBOX", "Label_7"]);
    assert_eq!(fixture.status().changes, 2, "one change for each message");
    let again = fixture.mark("m2", Mark::Label("Clienti".into()), true);
    assert!(again.changed.is_empty(), "nothing changed the second time");

    fixture.later_with(json!([clienti()]));
    let body = json!({ "ids": ["m1", "m2"], "addLabelIds": ["Label_7"], "removeLabelIds": [] });
    let sent = fixture.change_labels(204, &body, json!(""));
    fixture.sync().unwrap();
    sent.assert();
    assert!(fixture.changes_left().is_empty());
    assert_eq!(fixture.status().changes, 0);
}

#[test]
fn archives_stars_and_takes_a_label_off() {
    let mut fixture = Fixture::new();
    fixture.conversation();

    fixture.mark("m2", Mark::Inbox, false);
    fixture.mark("m2", Mark::Starred, true);

    assert_eq!(fixture.labels_of("m1"), ["STARRED"]);
    let m1 = crate::messages::read(&fixture.database, fixture.id_of("m1"));
    let summary = m1.unwrap().unwrap().summary;
    assert!(!summary.inbox && summary.starred);
    let undone = fixture.mark("m1", Mark::Label("Clienti".into()), false);
    assert!(undone.changed.is_empty() && undone.accounts.is_empty());
}

#[test]
fn makes_on_gmail_a_label_made_here_before_putting_it_on_the_messages() {
    let mut fixture = Fixture::new();
    fixture.conversation();
    fixture.mark("m1", Mark::Label("Viaggi/Roma".into()), true);
    assert_eq!(
        fixture.user_labels(),
        ["Clienti -", "Viaggi save", "Viaggi/Roma save"]
    );

    fixture.later_with(json!([
        clienti(),
        { "id": "Label_8", "name": "Viaggi", "type": "user" },
        { "id": "Label_9", "name": "Viaggi/Roma", "type": "user" },
    ]));
    let parent = fixture.label_call(
        "POST",
        "labels",
        json!({ "name": "Viaggi" }),
        json!({ "id": "Label_8", "name": "Viaggi" }),
    );
    let child = fixture.label_call(
        "POST",
        "labels",
        json!({ "name": "Viaggi/Roma" }),
        json!({ "id": "Label_9", "name": "Viaggi/Roma" }),
    );
    let body = json!({ "ids": ["m1", "m2"], "addLabelIds": ["Label_9"], "removeLabelIds": [] });
    let put = fixture.change_labels(204, &body, json!(""));
    fixture.sync().unwrap();

    [parent, child, put].iter().for_each(Mock::assert);
    assert_eq!(fixture.labels_of("m1"), ["INBOX", "Label_9"]);
    assert_eq!(
        fixture.user_labels(),
        ["Clienti -", "Viaggi -", "Viaggi/Roma -"]
    );
}

#[test]
fn takes_the_label_gmail_already_has_with_the_same_name() {
    let mut fixture = Fixture::new();
    fixture.conversation();
    let account = fixture.account;
    create_label(
        &mut fixture.database,
        "Viaggi",
        None,
        &Accounts::Listed(vec![account]),
    )
    .unwrap();

    fixture.later_with(json!([clienti(), { "id": "Label_8", "name": "viaggi", "type": "user" }]));
    fixture
        .gmail
        .mock("POST", "/gmail/v1/users/me/labels")
        .with_status(409)
        .with_body("{}")
        .create();
    let renamed = fixture.label_call(
        "PATCH",
        "labels/Label_8",
        json!({ "name": "Viaggi" }),
        json!({}),
    );
    fixture.sync().unwrap();

    renamed.assert();
    assert_eq!(
        fixture.column(
            "SELECT remote_label_id FROM cache.labels WHERE name = 'Viaggi' COLLATE NOCASE"
        ),
        ["Label_8"]
    );
}

#[test]
fn renames_a_label_with_those_inside_it() {
    let mut fixture = Fixture::new();
    fixture.conversation();
    let account = fixture.account;
    let accounts = Accounts::Listed(vec![account]);
    create_label(&mut fixture.database, "Clienti/Rossi", None, &accounts).unwrap();
    let color = palette()[0].clone();

    let edited = edit_label(
        &mut fixture.database,
        "Clienti",
        "Lavoro / Clienti",
        Some(&color),
    );

    assert_eq!(edited.unwrap(), [account]);
    assert_eq!(
        fixture.user_labels(),
        [
            "Lavoro save",
            "Lavoro/Clienti save",
            "Lavoro/Clienti/Rossi save"
        ]
    );
    fixture.later_with(json!([clienti()]));
    let patch = json!({ "name": "Lavoro/Clienti",
        "color": { "backgroundColor": color.background, "textColor": color.text } });
    let renamed = fixture.label_call("PATCH", "labels/Label_7", patch, json!({}));
    for (name, id) in [("Lavoro", "Label_1"), ("Lavoro/Clienti/Rossi", "Label_2")] {
        fixture.label_call(
            "POST",
            "labels",
            json!({ "name": name }),
            json!({ "id": id }),
        );
    }
    fixture.sync().unwrap();
    renamed.assert();
}

#[test]
fn deletes_a_label_and_moves_those_inside_it_up() {
    let mut fixture = Fixture::new();
    fixture.conversation();
    let account = fixture.account;
    fixture.mark("m1", Mark::Label("Clienti".into()), true);
    create_label(
        &mut fixture.database,
        "Clienti/Rossi",
        None,
        &Accounts::Listed(vec![account]),
    )
    .unwrap();

    assert_eq!(
        delete_label(&mut fixture.database, "clienti").unwrap(),
        [account]
    );

    assert_eq!(fixture.labels_of("m1"), ["INBOX"]);
    assert_eq!(fixture.user_labels(), ["Clienti delete", "Rossi save"]);
    assert!(fixture.changes_left().is_empty());
    let shown: Vec<_> = crate::messages::labels(&fixture.database)
        .unwrap()
        .into_iter()
        .map(|l| l.label.name)
        .collect();
    assert_eq!(shown, ["Rossi"]);

    fixture.later_with(json!([clienti()]));
    let made = fixture.label_call(
        "POST",
        "labels",
        json!({ "name": "Rossi" }),
        json!({ "id": "Label_2" }),
    );
    let deleted = fixture
        .gmail
        .mock("DELETE", "/gmail/v1/users/me/labels/Label_7")
        .with_status(204)
        .create();
    fixture.sync().unwrap();
    made.assert();
    deleted.assert();
}

#[test]
fn refuses_names_and_colours_gmail_would_refuse() {
    let mut fixture = Fixture::new();
    fixture.conversation();
    let accounts = Accounts::Listed(vec![fixture.account]);
    let database = &mut fixture.database;
    for name in ["", " / ", "a//b", "Inbox", "CATEGORY_SOCIAL"] {
        let made = create_label(database, name, None, &accounts);
        assert!(matches!(made, Err(LabelError::InvalidName)), "{name:?}");
    }
    let taken = create_label(database, "clienti", None, &accounts);
    assert!(matches!(taken, Err(LabelError::NameTaken)));
    let odd = LabelColor {
        background: "#123456".into(),
        text: "#ffffff".into(),
    };
    let colored = create_label(database, "Nuova", Some(&odd), &accounts);
    assert!(matches!(colored, Err(LabelError::InvalidColor)));
    let gone = edit_label(database, "Nessuna", "Altra", None);
    assert!(matches!(gone, Err(LabelError::Gone)));
}

#[test]
fn makes_a_tag_a_label_on_the_conversations_of_its_messages() {
    let mut fixture = Fixture::new();
    fixture.conversation();
    let (m1, account) = (fixture.id_of("m1"), fixture.account);
    crate::annotations::tag_message(&mut fixture.database, m1, "Da pagare").unwrap();
    let tag = crate::annotations::tags(&fixture.database).unwrap()[0]
        .label
        .id;

    let accounts = tag_to_label(&mut fixture.database, tag, true).unwrap();

    assert_eq!(accounts, [account]);
    assert_eq!(fixture.labels_of("m2").len(), 2);
    assert_eq!(fixture.user_labels(), ["Clienti -", "Da pagare save"]);
    assert!(
        crate::annotations::tags(&fixture.database)
            .unwrap()
            .is_empty()
    );
}
