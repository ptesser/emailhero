# Architecture

Internal architecture decisions for Email Enhancer. All tools remain local-only by default: no email
content, metadata, attachments, or tokens leave the machine without explicit user opt-in.

## Confirmed Stack

- **Desktop packaging**: Tauri v2 (`.dmg` on macOS, `.msi`/`.exe` on Windows, `.AppImage`/`.deb` on
  Linux) for third-party local installation with native OS keychain access and low memory footprint.
- **UI**: Angular (standalone components, signals, `OnPush`, built-in control flow, `inject()`),
  following the same conventions used in `omni`, with Taiga UI as the component library.
- **Languages**: English and Italian, with every UI string translatable from the first page. Angular
  native i18n makes one build per language (English at `/`, Italian at `/it/`). The app opens in the
  language of the system until the user picks one; switching reloads the window.
- **Look**: a light soft neubrutalism, set in `src/theme.scss` over Taiga's variables: flat colours,
  a 2px ink outline (deep blue `#1d1b33`, not black) around every box, round corners, and a small
  solid shadow only under buttons and the current item, which presses in when clicked. Violet
  `#6b5cff` is the main colour; headings in Space Grotesk, text in Inter, both bundled with the app.
- **Themes**: light (cream page `#f4efe6`) and a soft dark one (`#17161f`, off-white ink, the same
  high contrast), chosen at the bottom of the sidebar: System (the default, following macOS while
  the app is open), Light or Dark. Taiga's dark mode keeps the choice in the window's storage and puts the theme on the
  page; the title bar follows it through the window's only permission, `core:window:allow-set-theme`.
  HTML mail stays on its own light sheet, as its sender drew it; plain-text mail follows the theme.
  In the dark theme the undo notices turn light, and Gmail label colours become a tint under light
  text.
- **Shared core**: Rust library crate (`workspaces/core`) consumed by the Tauri shell in
  `workspaces/client/src-tauri` so future CLI or companion tools can reuse sync, search, analytics,
  AI, and export/import logic directly.

## Workspace Layout (Planned)

| Path | Purpose |
|---|---|
| `workspaces/core` | Rust crate: `MailProvider`, `AiProvider`, SQLite stores, search, analytics, export/import |
| `workspaces/client` | Angular app and Tauri v2 desktop wrapper (`src-tauri/`) |
| `fixtures` | Synthetic mail datasets and export bundles (never real accounts) |

## Authentication and Provider Scope

- **Google OAuth (BYO)**: users supply their own Google Cloud OAuth Desktop client ID (and optional
  secret) once, for all accounts. Each account then goes through the normal Google sign-in in the
  system browser: loopback redirect on a random port, PKCE, and a `state` check. The user guide is
  [google-setup.md](google-setup.md).
- **Secrets**: OAuth tokens and optional cloud AI API keys live exclusively in the OS keychain
  (macOS Keychain, Windows Credential Manager, Linux Secret Service). They are never written to
  SQLite or export archives. One entry holds the Google client, and one per account its refresh token
  with the client that obtained it. The client secret is never sent back to the window.
- **Gmail scope**: `gmail.modify`, with incremental sync via Gmail `historyId`. The app uses it to read
  the mail and to change its labels, such as `UNREAD`; Google describes it as able to send too, and
  the app says so where it asks. It cannot delete for good. Google has no incremental authorization
  for desktop apps, so an account connected when the app asked for `gmail.readonly` keeps reading
  and is asked to connect again (`accounts.can_change_mail`). It sends the mail written in the app
  (see Writing Mail); Gmail's own drafts stay out.
- **Gmail labels in the app**: each message carries the labels the user made, with the colours chosen
  in Gmail, and whether it is starred or important. System labels and categories (Promotions,
  Social…) are not shown. The labels of all accounts are listed together by name, with their
  messages, and a label is a filter beside the search. A slash in a name nests the label under
  another, as in Gmail: the sidebar indents it, and a chip dims its parents. Where the account can
  change its mail, labels are put on and taken off from the message (`L` opens the choice) or from
  conversations chosen in the list, each choice applied at once and undone from the notice; the
  sidebar makes, changes, hides and deletes them, and tells how many changes wait for Gmail. A hidden
  label stays in Gmail and is only left out of the sidebar (`hiddenLabels` in the view settings).
- **Several conversations at once**: a bar always at the top of the list, so that choosing moves
  nothing, has a box that chooses all the loaded conversations, or none; Shift with a click chooses
  those between the last box and this one. With a choice the bar archives, marks read (or unread
  when all are read), stars, labels and deletes them. The deletion goes one conversation after the
  other through the queue to Gmail, and its notice takes them all back.
- **Tags are not Gmail labels**: tag names are local and shared by all accounts, labels belong to one
  Gmail account. A tag can be made a label: on the conversations of its messages, in their accounts,
  with the closest Gmail colour; the tag then goes.
- **Multi-provider**: all mail access goes through a `MailProvider` trait so IMAP/SMTP and Microsoft
  Graph adapters can be added without changing UI, search, or analytics layers.

## Local Persistence

Data lives in the OS application data directory (never inside the repository), split into three
SQLite databases:

1. **`workspace.db`** (small, durable user state — source of truth):
   - Non-secret account metadata (provider, email address, stable `account_fingerprint`)
   - Local tags and notes on messages; later categories and custom rules/filters
   - Saved searches, dashboard configurations, AI prompt templates
   - User-confirmed or edited AI artifacts (summaries, action items)
2. **`cache.db`** (large, rebuildable from providers):
   - Synced messages, headers, threads, bodies, attachment references
   - Sync cursors (`historyId`, IMAP `UIDVALIDITY`)
   - `FTS5` full-text index
3. **`embeddings.db`** (large, rebuildable by the local model): what each message means to a model,
   by the stable key of the message, so that it outlives a rebuilt `cache.db`. It can hold the vectors
   of several models, about 140 MB each for 30,000 messages with bge-m3.

`cache.db` and `embeddings.db` can be deleted and rebuilt from scratch without losing anything in
`workspace.db`. Queries that combine cached mail and local annotations use
SQLite `ATTACH DATABASE`.

`Database::open` in `workspaces/core/src/storage` creates or migrates the files and attaches
`cache.db` as `cache` and `embeddings.db` as `vectors`:

- **Migrations** are the numbered SQL files in `storage/workspace`, `storage/cache` and
  `storage/embeddings`, listed in
  `storage/migrations.rs` and applied by `rusqlite_migration`. A released migration never changes;
  a new one is added. Tables arrive with the feature that uses them.
- **A cache or an index that is damaged or written by a newer app** is deleted and created again,
  empty.
- **A workspace in the same state** is never touched: the app reports the error.
- **Removing an account** deletes its credentials, its cached mail and its vectors. Tags and notes stay, with the
  account marked as disconnected, and return when it is connected again; the user can erase them
  instead. The database itself refuses to delete an account that still has them.
- The files share no row ids: they join on provider, account fingerprint and remote message id.
- With WAL, a transaction is atomic within each file, not across them.

## Gmail Sync

`workspaces/core/src/gmail` copies a mailbox into `cache.db`; the desktop shell runs it on one thread
per account, when the app starts, every 5 minutes while it is open, and on request.

- **Period**: the last 12 months at first, kept in `accounts.sync_since` of `workspace.db`. The user
  can add 12 months at a time or ask for all the mail. Mail already downloaded stays.
- **First sync**: lists the ids, saves them in `pending_messages`, then downloads them newest first.
  Each message is saved on its own, so an interrupted sync goes on from there.
- **Next syncs**: `history.list` from the last `historyId`. When Gmail has forgotten that far back,
  the whole period is compared again, without downloading known messages twice.
- **Not copied**: spam, trash, and the content of attachments. An attachment keeps its name, type,
  size, part id and a link to its message in Gmail, as Google has no public address for a single
  attachment. Links inside a message, such as Drive files, stay in its HTML.
- **Pace**: Google allows 6,000 quota units a minute per user and a full message costs 60; the client
  stays at 5,400, about 90 messages a minute. The API is free on Google's Standard Tier.
- **AI features**: from February 2027 Google requires "external AI agents or similar access tools" to
  read Workspace data through its MCP servers or `gwscli`. Check whether that covers AI over the local
  copy before building it ([usage tiers](https://developers.google.com/workspace/guides/quota-usage-tiers)).

## Reading Messages

The HTML of a message is written by strangers, so `message-body` treats it as hostile:

- It is shown in an `iframe` with `sandbox="allow-popups"`: no script, no form, no access to the app.
- A policy of its own blocks every request. Remote images are among them, as they tell the sender who
  read the message and when.
- Links can only ask for a new window. The shell refuses to open any, and hands `http`, `https` and
  `mailto` addresses to the system (`src-tauri/src/links.rs`). The links of the app go the same way.

Opening a message marks its whole conversation read, once, as Gmail does; marked unread again, the
message stays so while it is open. The change is made in `cache.db` at once and kept in
`cache.label_changes`; a sync starts at once. Each sync first reads Gmail's history: a queued message
that became read or unread there since the last sync was changed by the user on Gmail after
marking it here, and Gmail wins. What the app itself sent is kept in `cache.sent_label_changes` until
the history has gone past it, so that it is not taken for such a change. The rest is sent with
`messages.batchModify`, and put back over the labels the sync copies until Gmail has it. Gmail does
not tell when a change was made, so one made on Gmail shortly before marking here, between two
syncs, also wins. For an account connected to read only, the changes wait for it to be connected
again.

Labels go the same way, `UNREAD` being one of them: putting a label on a conversation, taking it off,
archiving (taking `INBOX` off), starring and marking important change every message of the
conversation, as Gmail does, and are undone from the notice. Labels are known by name, as the UI
shows the same name of several accounts as one: a label put on a conversation of an account that
lacks it is made there, with the colour it has elsewhere. Labels are made, renamed, recoloured and
deleted in `cache.labels` at once, marked by `change` (`save` or `delete`); one made here has an id
starting with `app:` until Gmail gives it its own. The sync sends these first, parents before the
labels inside them, before copying Gmail's labels, which leave the marked ones alone. Renaming a
label renames those inside it, as their names begin with it; deleting one moves those inside it to
the first level. Colours come from a palette of Gmail's own, readable together
(`gmail/labels.rs`); a label Gmail refuses or no longer has is left to Gmail's copy. A label Gmail
already has with the same name becomes the one made here.

Deleting moves a message, or a whole conversation, to Gmail's trash, where Gmail keeps it for 30
days; deleting for good would need the full Gmail scope. The app hides it at once through
`cache.trash_changes`, by Gmail id, and starts a sync, which sends `messages.trash`. The message stays
hidden until Gmail's history drops it from `cache.db`. Undoing forgets a change Gmail has not had yet,
or sends `messages.untrash`; the history then brings the message back. Tags and notes stay in
`workspace.db`, ready for the message if it comes back from the trash. In the list, each row shows
its quick actions over the time, under the pointer or with the focus: mark read or unread, open in
Gmail, delete. A conversation's act on all its messages, a reply's on that reply only; the open
message has its own Delete. Nothing asks first: a notice at the bottom, in the opposite theme, tells how many messages
went and offers Undo for 8 seconds, paused while the pointer rests on it, with a bar for the time
left, or the seconds when motion is reduced. A new deletion replaces the notice, and Undo takes
back only the last one.

## Writing Mail

`workspaces/core/src/compose` keeps what writing needs in `workspace.db`:

- A signature for each account, as HTML, which goes in new mail and, when the user says so, in replies
  and forwards. It stays in the app, apart from the one set on Gmail.
- Drafts, saved as the user writes, until they are sent or thrown away; each is the account and a
  JSON document. A reply, a reply to all and a forward start from the message: its account, the
  recipients without the account's own address, the subject with `Re:` or `Fwd:` once, and, for a
  forward, the attachments that are not inline.
- Files attached to a draft are copied into the `outgoing` folder of the app data, so the draft keeps
  them when the original moves, and sending reads files from there only.

Sending builds the message in MIME with `lettre` (HTML with a plain text beside it, made by
`html2text`) and uploads it to `messages.send`, in the conversation of the message it answers or
forwards, with `In-Reply-To` and `References`. The body comes from the window as the reader will
see it: what the user wrote, the signature and the quoted message. The sender's name is the one set
on Gmail (`settings.sendAs`). The attachments of a forwarded message are downloaded again by name and
size, as Gmail gives them a new id each time. Gmail's limit of 25 MB is checked before anything is
called. A server error is never tried again, since Gmail may already have sent the message; the
draft stays until the send succeeds. The wait to undo a send is the window's: nothing reaches Gmail
before it ends.

The window writes in the reading pane: a reply or a forward stays at the bottom of the pane under its
message, at most about half of it, with its text scrolling and Send in sight; it can be reduced to a
bar or spread over the pane. A new mail takes the place of the message. A reply shows its recipients
and subject in one line until they are to be changed. A mail that does not leave comes back with the
reason and Try again. A reply can bring the message answered into its text, one quote for each
paragraph, to answer it point by point: each piece can be taken away or answered right under it, and
the draft remembers that the quote is no longer to be added at the end. Opening a reply, a forward or a new mail again goes on with the draft kept for the same
message, or the last new one. The editor is tiptap with the few marks mail asks for, as
`@taiga-ui/editor` needs about forty packages of peers; the signature and the quoted message are shown
in the isolated frame of message bodies.

## Tags and Notes

`workspaces/core/src/annotations.rs` writes them in `workspace.db`, on the stable key of the message, so
they survive a rebuilt cache. They never leave the computer.

- Names are unique whatever the case, and a double quote in them becomes a space, as the search uses it.
- The colour is a position in a palette of 8 that the UI owns (`shared/tag-label`). A new tag takes the
  one that fewest tags have.
- A note can be changed; it keeps the date it was written on. The notes are in a panel at the right of
  the message, which the user can close; the app remembers it, as it does for the sidebar.
- A message with no tag and no note left is forgotten, so that its account can be removed whole.

## Search and Analytics

- **Search**: SQLite `FTS5`, ignoring case and accents. `workspaces/core/src/search.rs` turns the query
  into SQL conditions, all to be met:

  | Term | Finds |
  |---|---|
  | `word`, `"some words"` | Subject, sender or text, each by its beginning; any part of a note |
  | `from:`, `to:`, `subject:` | The sender, any recipient, the subject |
  | `label:` or `in:`, `is:unread` | Gmail labels, by their whole name |
  | `tag:` | Local tags, by their whole name |
  | `has:note` | Messages with a local note |
  | `has:attachment` | Attachments that are not inside the text |
  | `after:`, `before:` | Days as `2026-01-31`, in the local time; `after` includes the day |
  | `-term` | Excludes any of the above |

  What is not a known filter is searched as text.
- **Filters**: one bar, the same in Messages, Dashboard and Topics, remembered on this
  computer (`core/mail-filters.ts`); `search::Filters` adds their conditions to those of the words.
  Its menus are Taiga selects; the Gmail label menu is a combo box that finds a label by part of its
  name and otherwise shows the sublabel tree (`shared/label-select`).
  Place and label are about the conversation, as in Gmail: a message belongs to the inbox when any
  message of its conversation has the label `INBOX`, and is archived otherwise, as when a filter of
  Gmail skips the inbox; likewise for a Gmail label. The period is in calendar months that end now,
  the current one included, or all the mail. It starts on the inbox of the last 12 months.
- **Conversations**: the same search can return whole conversations, those with at least a message that
  matches, each with all its replies. The index `messages_by_conversation` holds the expression that
  tells them apart, so `messages.rs` has to use the same one.
- **Search by meaning**: `workspaces/core/src/semantic`, off until the user turns it on.
  - **Index**: the local Ollama turns each message into a unit vector, the latest first, a batch at a
    time, so that the work can stop and go on later; only new messages are read after that. The text
    is the subject and what the writer wrote, without quoted mail and signature, cut at 2,000
    characters. Drafts are left out; newsletters and mail from no-reply addresses are marked as read
    with an empty vector, so they are never sent.
  - **Topic**: the query is turned into a vector too. A conversation is the mean of its messages; the
    50 closest to the query (cosine at least 0.5) are shown, each linked to its 4 closest among them
    (at least 0.6, strong from 0.75), with the people they share. Nothing is stored: 30,000 vectors
    are read and compared in about 50 ms. The thresholds suit bge-m3, the default model.
  - **Topics**: the graph has its own section, `/topics`, with the settings at `/topics/settings`.
    The last topic is remembered, so that it is there again after opening one of its messages.
  - **Ollama**: only `127.0.0.1:11434`, without proxy. The app checks that it runs and has the model,
    and tells the user how to start it or download the model; it never installs anything.
- **Dashboard**: `workspaces/core/src/dashboard` reads the downloaded mail that passes the filters, in
  the local time and without drafts; with all the mail, from the month of the oldest message. Replies
  are still looked for before the period. DuckDB can be added later as a read-only OLAP
  layer if message volumes warrant it.

  | Figure | Definition |
  |---|---|
  | Sent | Has the Gmail label `SENT`, or comes from the address of the account; the rest is received |
  | Unread | Received with the Gmail label `UNREAD`, as marked here or on Gmail |
  | Reply time | Median time from a received message to the next one of the user in the conversation |
  | Waiting for the user | The last message is not theirs and is more than 2 days old; mail in the Gmail categories (promotions, social, updates, forums) or from a no-reply address is left out |
  | Waiting for others | The last message is the user's, and asks something (`?` outside quoted mail) or is in a conversation with the Gmail label the user chose |

  The 10 Gmail labels with the most messages are listed too, system labels and categories left out.

  The index `messages_by_conversation` also holds the sender, so that the figures never open the texts
  except the last message of a conversation.
- **Links between pages**: `/messages` takes `query` and `message` in its address, so a figure or a
  topic opens the messages behind it; the filters are shared.

## AI Support

- All AI calls go through an `AiProvider` trait.
- **Default**: local Ollama on `127.0.0.1:11434` (chat + embeddings), keeping all data on device.
  Embeddings use bge-m3 unless the user picks another model.
- **Opt-in cloud providers**: external AI providers may be enabled explicitly by the user per
  provider/action, with API keys stored in the OS keychain and clear indication before sending
  content off-device.

## Export and Import

Two complementary mechanisms protect local user data (`workspaces/core/src/export`):

1. **Consistent snapshot backup**: before every import, `VACUUM main INTO` copies `workspace.db` to
   `backups/workspace-before-import-<unix ms>.db` beside it (never copying a live WAL file directly).
   Backups are kept until the user deletes them.
2. **Portable versioned archive** (`email-enhancer-export-v1.zip`, written to a `.part` file and
   renamed when complete):
   - `manifest.json`: `schema_version`, app version, `created_at` (Unix ms), the sections included,
     and the SHA-256 of each file. An import refuses a file whose checksum does not match, or whose
     `schema_version` is newer than the app's.
   - `annotations.json` (always): tags with colour and dates, and per account (provider, fingerprint,
     address) the messages that carry tags or notes, by stable key.
   - `settings.json` (optional): the `settings` table of `workspace.db` and, as an opaque value, the
     settings the window keeps in its own storage.
   - `accounts.json` (optional): addresses, how far back to sync and the signatures; never an access.
   - `messages.jsonl` (optional, off by default): one downloaded message a line, as an archive; an
     import leaves it in the file.
   - **Never** includes OAuth tokens, secrets, or rebuildable embeddings.

The **Data** page (sidebar, after Accounts) exports and imports. The shell opens the system's file
dialogs itself (`tauri-plugin-dialog`, from Rust), so the window holds no file-system permission, and
uses a connection of its own so that a long export does not hold the one the window uses. The
settings of the window travel as an opaque value; after an import that uses them, they apply once
the app opens again.

### Reconciliation and Import Safety

- Local records reference messages via stable keys: `(provider, account_fingerprint,
  remote_message_id)` with RFC 5322 `Message-ID` fallback within the same account, never internal
  SQLite row IDs.
- Tags and notes belong to one account: the same email received by two accounts is two messages.
  Only an import may link them by `Message-ID`, and the user confirms each proposal in the preview.
- Import always supports a dry-run preview: the same merge in a transaction that is rolled back,
  counting new items, conflicting ones (here and in the file, but different), and orphaned ones (on
  mail not downloaded here; they show once it is). An account the file names but this computer lacks
  is added disconnected, to connect again.
- Merge modes for a tag colour or a note present on both sides: `keep_newest` (default, by
  `updated_at`), `skip` (keep the one here), `overwrite` (take the file's). A note is the same note
  when it was written at the same time on the same message.
- Settings carry no date: those here stay unless the mode is `overwrite` or this computer has none.
  A signature goes the same way, account by account.
- Future `schema_version`s will be migrated on import, keyed by the manifest's version.
