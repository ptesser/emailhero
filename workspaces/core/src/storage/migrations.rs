use rusqlite_migration::{M, Migrations};

// Append only: a released migration never changes, or existing databases would miss the change.
const WORKSPACE: &[M] = &[
    M::up(include_str!("workspace/001_accounts_tags_notes.sql")),
    M::up(include_str!("workspace/002_disconnected_accounts.sql")),
    M::up(include_str!("workspace/003_sync_since.sql")),
    M::up(include_str!("workspace/004_tag_colors.sql")),
];
const CACHE: &[M] = &[
    M::up(include_str!("cache/001_messages.sql")),
    M::up(include_str!("cache/002_gmail_sync.sql")),
    M::up(include_str!("cache/003_conversations.sql")),
    M::up(include_str!("cache/004_dashboard.sql")),
];

pub const WORKSPACE_MIGRATIONS: Migrations = Migrations::from_slice(WORKSPACE);
pub const CACHE_MIGRATIONS: Migrations = Migrations::from_slice(CACHE);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn workspace_migrations_are_valid() {
        WORKSPACE_MIGRATIONS.validate().unwrap();
    }

    #[test]
    fn cache_migrations_are_valid() {
        CACHE_MIGRATIONS.validate().unwrap();
    }
}
