use std::{fs, io::Write, path::Path};

use serde_json::json;
use tempfile::TempDir;
use zip::{ZipArchive, ZipWriter, write::SimpleFileOptions};

use super::*;
use crate::{
    accounts,
    annotations::{add_note, notes, tag_message, tags},
    compose::{Signature, set_signature, signature},
    messages::testing::mail,
    storage::Database,
};

const ALL: ExportChoice = ExportChoice {
    settings: true,
    accounts: true,
    mail: true,
};

/// The mail of the fixture with a tag on 1 and 3 and a note on 2.
fn annotated() -> (TempDir, Database) {
    let (dir, mut database) = mail();
    tag_message(&mut database, 1, "Da pagare").unwrap();
    tag_message(&mut database, 3, "Da pagare").unwrap();
    add_note(&mut database, 2, "Chiamare Eve").unwrap();
    database
        .connection()
        .execute(
            "INSERT INTO settings VALUES ('semantic.model', 'bge-m3')",
            [],
        )
        .unwrap();
    (dir, database)
}

fn exported(database: &Database, choice: ExportChoice) -> (TempDir, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("email-enhancer-export.zip");
    export(
        database,
        &file,
        choice,
        Some(json!({ "language": "it" })),
        "0.1.0",
    )
    .unwrap();
    (dir, file)
}

fn empty() -> (TempDir, Database) {
    let dir = tempfile::tempdir().unwrap();
    let database = Database::open_in(&dir);
    (dir, database)
}

fn count(database: &Database, table: &str) -> i64 {
    database
        .connection()
        .query_row(&format!("SELECT count(*) FROM {table}"), [], |row| {
            row.get(0)
        })
        .unwrap()
}

fn entries(file: &Path) -> Vec<String> {
    let zip = ZipArchive::new(fs::File::open(file).unwrap()).unwrap();
    let mut names: Vec<_> = zip
        .file_names()
        .map(|name| name.unwrap().into_owned())
        .collect();
    names.sort();
    names
}

#[test]
fn writes_each_part_chosen_and_nothing_secret() {
    let (_dir, database) = annotated();
    let (_out, file) = exported(&database, ALL);
    assert_eq!(
        entries(&file),
        [
            "accounts.json",
            "annotations.json",
            "manifest.json",
            "messages.jsonl",
            "settings.json"
        ]
    );

    let (_out, file) = exported(&database, ExportChoice::default());
    assert_eq!(entries(&file), ["annotations.json", "manifest.json"]);
    assert!(!file.with_extension("zip.part").exists());

    let size = estimate(&database).unwrap();
    assert!(size.annotations > 0 && size.mail > size.annotations);
}

#[test]
fn copies_the_downloaded_mail_one_message_a_line() {
    let (_dir, database) = annotated();
    let (_out, file) = exported(&database, ALL);
    let mut zip = ZipArchive::new(fs::File::open(&file).unwrap()).unwrap();
    let mut text = String::new();
    std::io::Read::read_to_string(&mut zip.by_name("messages.jsonl").unwrap(), &mut text).unwrap();

    let lines: Vec<serde_json::Value> = text
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(lines.len(), 3);
    assert_eq!(lines[0]["subject"], "Fattura");
    assert_eq!(lines[0]["labels"], json!(["Da fare", "INBOX", "STARRED"]));
    assert_eq!(lines[0]["recipients"][1]["address"], "Team@Example.com");
    assert_eq!(lines[0]["attachments"][0]["file_name"], "a.pdf");
}

#[test]
fn brings_tags_and_notes_to_a_computer_without_the_mail_yet() {
    let (_dir, source) = annotated();
    let (_out, file) = exported(&source, ALL);
    let (dir, mut target) = empty();

    let shown = preview(&mut target, &file).unwrap();
    assert_eq!(
        shown.counts,
        ImportCounts {
            new: 1,
            conflicting: 0,
            orphaned: 3
        }
    );
    assert_eq!(shown.new_accounts, ["ada@example.com", "work@example.com"]);
    assert_eq!(count(&target, "accounts") + count(&target, "notes"), 0);

    let outcome = import(
        &mut target,
        &file,
        MergeStrategy::KeepNewest,
        &dir.path().join("backups"),
    )
    .unwrap();
    assert_eq!(outcome.counts, shown.counts);
    assert_eq!(outcome.client_settings, Some(json!({ "language": "it" })));
    assert!(outcome.backup.exists());
    let accounts = accounts::list(&target).unwrap();
    assert!(accounts.iter().all(|account| !account.connected));
    assert_eq!(
        (count(&target, "message_tags"), count(&target, "notes")),
        (2, 1)
    );
    assert_eq!(count(&target, "settings"), 1);

    let again = preview(&mut target, &file).unwrap();
    assert_eq!(again.counts, ImportCounts::default());
    assert!(again.new_accounts.is_empty());
}

#[test]
fn shows_the_imported_tags_and_notes_on_the_mail_downloaded_here() {
    let (_dir, source) = annotated();
    let (_out, file) = exported(&source, ExportChoice::default());
    let (dir, mut target) = mail();

    let outcome = import(&mut target, &file, MergeStrategy::KeepNewest, dir.path()).unwrap();

    assert_eq!(
        outcome.counts,
        ImportCounts {
            new: 4,
            conflicting: 0,
            orphaned: 0
        }
    );
    assert_eq!(outcome.client_settings, None);
    assert_eq!(tags(&target).unwrap()[0].messages, 2);
    assert_eq!(notes(&target, 2).unwrap()[0].body, "Chiamare Eve");
}

#[test]
fn settles_a_note_changed_on_both_sides_as_asked() {
    let (_dir, source) = annotated();
    let note = |database: &Database| notes(database, 2).unwrap()[0].clone();
    let (dir, mut target) = mail();
    let (_out, file) = exported(&source, ExportChoice::default());
    import(&mut target, &file, MergeStrategy::KeepNewest, dir.path()).unwrap();
    let older = note(&target);
    let at = |database: &Database, id: i64, body: &str, time: i64| {
        database
            .connection()
            .execute(
                "UPDATE notes SET body = ?2, updated_at = ?3 WHERE id = ?1",
                rusqlite::params![id, body, time],
            )
            .unwrap();
    };
    at(&source, note(&source).id, "Chiamata fatta", i64::MAX - 1);
    at(&target, older.id, "Richiamare", older.created_at + 1);
    let (_out, file) = exported(&source, ExportChoice::default());

    for (strategy, expected) in [
        (MergeStrategy::Skip, "Richiamare"),
        (MergeStrategy::KeepNewest, "Chiamata fatta"),
    ] {
        let outcome = import(&mut target, &file, strategy, dir.path()).unwrap();
        assert_eq!(outcome.counts.conflicting, 1);
        assert_eq!(note(&target).body, expected);
    }

    at(&target, older.id, "Richiamare", i64::MAX);
    import(&mut target, &file, MergeStrategy::KeepNewest, dir.path()).unwrap();
    assert_eq!(note(&target).body, "Richiamare");
    import(&mut target, &file, MergeStrategy::Overwrite, dir.path()).unwrap();
    assert_eq!(note(&target).body, "Chiamata fatta");
    assert_eq!(count(&target, "notes"), 1);
}

#[test]
fn keeps_the_settings_here_unless_the_file_is_to_win() {
    let (_dir, source) = annotated();
    let (_out, file) = exported(&source, ALL);
    let (dir, mut target) = mail();
    target
        .connection()
        .execute(
            "INSERT INTO settings VALUES ('semantic.model', 'qwen3-embedding:4b')",
            [],
        )
        .unwrap();
    let model = |database: &Database| -> String {
        database
            .connection()
            .query_row("SELECT value FROM settings", [], |row| row.get(0))
            .unwrap()
    };

    let kept = import(&mut target, &file, MergeStrategy::KeepNewest, dir.path()).unwrap();
    assert_eq!(
        (kept.client_settings, model(&target).as_str()),
        (None, "qwen3-embedding:4b")
    );

    let taken = import(&mut target, &file, MergeStrategy::Overwrite, dir.path()).unwrap();
    assert_eq!(taken.client_settings, Some(json!({ "language": "it" })));
    assert_eq!(model(&target), "bge-m3");
}

#[test]
fn brings_the_signatures_and_keeps_the_ones_here() {
    let (_dir, source) = annotated();
    let signed = |html: &str| Signature {
        html: html.into(),
        on_replies: true,
    };
    set_signature(&source, 1, &signed("<b>Ada</b>")).unwrap();
    set_signature(&source, 2, &signed("<i>Work</i>")).unwrap();
    let (_out, file) = exported(&source, ALL);
    let (dir, mut target) = mail();
    set_signature(&target, 2, &signed("Here")).unwrap();

    import(&mut target, &file, MergeStrategy::KeepNewest, dir.path()).unwrap();
    assert_eq!(signature(&target, 1).unwrap(), signed("<b>Ada</b>"));
    assert_eq!(signature(&target, 2).unwrap().html, "Here");

    import(&mut target, &file, MergeStrategy::Overwrite, dir.path()).unwrap();
    assert_eq!(signature(&target, 2).unwrap().html, "<i>Work</i>");
}

#[test]
fn backs_up_the_data_before_the_import() {
    let (_dir, source) = annotated();
    let (_out, file) = exported(&source, ExportChoice::default());
    let (dir, mut target) = mail();
    add_note(&mut target, 1, "Prima").unwrap();

    let outcome = import(
        &mut target,
        &file,
        MergeStrategy::KeepNewest,
        &dir.path().join("b"),
    )
    .unwrap();

    let backup = rusqlite::Connection::open(&outcome.backup).unwrap();
    let before: i64 = backup
        .query_row("SELECT count(*) FROM notes", [], |row| row.get(0))
        .unwrap();
    assert_eq!((before, count(&target, "notes")), (1, 2));
}

fn rewrite(file: &Path, change: impl Fn(&str, Vec<u8>) -> Vec<u8>) {
    let mut zip = ZipArchive::new(fs::File::open(file).unwrap()).unwrap();
    let mut files = Vec::new();
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i).unwrap();
        let mut bytes = Vec::new();
        std::io::Read::read_to_end(&mut entry, &mut bytes).unwrap();
        files.push((entry.name().unwrap().into_owned(), bytes));
    }
    let mut out = ZipWriter::new(fs::File::create(file).unwrap());
    for (name, bytes) in files {
        out.start_file(&name, SimpleFileOptions::default()).unwrap();
        out.write_all(&change(&name, bytes)).unwrap();
    }
    out.finish().unwrap();
}

#[test]
fn refuses_a_damaged_file_a_newer_one_and_any_other() {
    let (_dir, source) = annotated();
    let (dir, mut target) = mail();
    let error = |file: &Path, target: &mut Database| preview(target, file).unwrap_err().to_string();

    let (_out, damaged) = exported(&source, ExportChoice::default());
    rewrite(&damaged, |name, bytes| {
        if name == "annotations.json" {
            String::from_utf8(bytes)
                .unwrap()
                .replace("Chiamare", "Chiamate")
                .into_bytes()
        } else {
            bytes
        }
    });
    assert_eq!(
        error(&damaged, &mut target),
        "annotations.json in the file is damaged"
    );

    let (_out, newer) = exported(&source, ExportChoice::default());
    rewrite(&newer, |name, bytes| {
        if name == "manifest.json" {
            String::from_utf8(bytes)
                .unwrap()
                .replace("\"schema_version\": 1", "\"schema_version\": 2")
                .into_bytes()
        } else {
            bytes
        }
    });
    assert_eq!(
        error(&newer, &mut target),
        "the file was exported by a newer version of the app"
    );

    let other = dir.path().join("other.zip");
    fs::write(&other, b"not a zip").unwrap();
    assert_eq!(
        error(&other, &mut target),
        "the file is not an export of Email Enhancer"
    );
    assert_eq!(count(&target, "notes"), 0);
}
