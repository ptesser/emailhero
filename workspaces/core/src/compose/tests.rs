use std::fs;

use super::*;
use crate::{messages::testing::mail, storage::Database};

fn sign(database: &Database, account: i64, on_replies: bool) {
    let signature = Signature {
        html: " <b>Ada</b> ".into(),
        on_replies,
    };
    set_signature(database, account, &signature).unwrap();
}

#[test]
fn keeps_a_signature_for_each_account() {
    let (_dir, database) = mail();
    assert_eq!(signature(&database, 1).unwrap(), Signature::default());

    sign(&database, 1, true);

    let kept = signature(&database, 1).unwrap();
    assert_eq!((kept.html.as_str(), kept.on_replies), ("<b>Ada</b>", true));
    assert_eq!(signature(&database, 2).unwrap(), Signature::default());
    assert!(matches!(
        set_signature(&database, 9, &kept),
        Err(ComposeError::UnknownAccount)
    ));
}

#[test]
fn begins_a_new_mail_with_the_signature() {
    let (_dir, database) = mail();

    let started = start(&database, Kind::New, None, 2).unwrap();

    assert_eq!(started.account_id, 2);
    assert!(started.content.signature && started.content.to.is_empty());
}

#[test]
fn answers_the_sender_and_everyone_else_but_the_account() {
    let (_dir, database) = mail();
    sign(&database, 1, false);

    let reply = start(&database, Kind::Reply, Some(1), 2).unwrap();
    let all = start(&database, Kind::ReplyAll, Some(1), 2)
        .unwrap()
        .content;

    assert_eq!(reply.account_id, 1, "from the account of the message");
    assert_eq!(reply.content.to, ["Bob Verdi <bob@shop.example>"]);
    assert_eq!(reply.content.subject, "Re: Fattura");
    assert_eq!(reply.content.original.as_deref(), Some("r1"));
    assert!(!reply.content.signature, "not in replies unless asked");
    assert_eq!(all.to, ["Bob Verdi <bob@shop.example>"]);
    assert_eq!(all.cc, ["Team@Example.com"]);
}

#[test]
fn forwards_the_attachments_that_are_not_inline() {
    let (_dir, database) = mail();
    sign(&database, 1, true);

    let forward = start(&database, Kind::Forward, Some(1), 1).unwrap().content;

    assert!(forward.to.is_empty() && forward.signature);
    assert_eq!(forward.subject, "Fwd: Fattura");
    assert_eq!(forward.forwarded.len(), 1);
    assert_eq!(forward.forwarded[0].name, "a.pdf");
}

#[test]
fn keeps_drafts_until_they_go() {
    let (dir, database) = mail();
    let outgoing = dir.path().join("outgoing");
    let source = dir.path().join("note.txt");
    fs::write(&source, "ciao").unwrap();
    let mut content = start(&database, Kind::New, None, 1).unwrap().content;
    content.subject = "Prova".into();
    content.files.push(attach(&outgoing, &source).unwrap());
    assert_eq!(content.files[0].name, "note.txt");
    assert_eq!(content.files[0].size_bytes, 4);

    let first = save_draft(&database, None, 1, &content).unwrap();
    content.subject = "Prova 2".into();
    save_draft(&database, Some(first.id), 1, &content).unwrap();

    let all = drafts(&database).unwrap();
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].content.subject, "Prova 2");
    assert!(matches!(
        save_draft(&database, Some(99), 1, &content),
        Err(ComposeError::UnknownDraft)
    ));
    assert!(matches!(
        save_draft(&database, None, 9, &content),
        Err(ComposeError::UnknownAccount)
    ));

    delete_draft(&database, &outgoing, first.id).unwrap();
    assert!(drafts(&database).unwrap().is_empty());
    assert_eq!(
        fs::read_dir(&outgoing).unwrap().count(),
        0,
        "its copies go too"
    );
}

#[test]
fn never_reads_a_file_out_of_the_outgoing_folder() {
    let (dir, _database) = mail();
    assert!(files::copy_path(dir.path(), "../workspace.db").is_none());
    assert!(files::copy_path(dir.path(), "").is_none());
    detach(dir.path(), "/etc/passwd").unwrap();
}

#[test]
fn keeps_a_quote_cut_into_pieces_and_reads_older_drafts() {
    let (_dir, database) = mail();
    let mut content = start(&database, Kind::New, None, 1).unwrap().content;
    content.inline_quote = true;
    let saved = save_draft(&database, None, 1, &content).unwrap();
    assert!(
        draft(&database, saved.id)
            .unwrap()
            .unwrap()
            .content
            .inline_quote
    );

    let older = serde_json::to_value(&content).unwrap();
    let mut older = older.as_object().unwrap().clone();
    older.remove("inlineQuote");
    database
        .connection()
        .execute(
            "UPDATE drafts SET content = ?1 WHERE id = ?2",
            (serde_json::Value::Object(older).to_string(), saved.id),
        )
        .unwrap();
    assert!(
        !draft(&database, saved.id)
            .unwrap()
            .unwrap()
            .content
            .inline_quote
    );
}
